//! Rust preparation of a Druid against the pinned Go exporter.
//!
//! Each case is a Druid fixture request without buffs, debuffs, consumables, professions and tanks
//! (see tools/druid_prepare_goldens.py), so what it prepares is the Druid's own: its spells, forms,
//! talent auras, class effects, energy and stats. The goldens keep a digest of every spell, aura and effect Go
//! exported, so a failure names the item that changed. Regenerate them only from the Go exporter.

use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::PathBuf};

#[derive(Deserialize)]
struct Golden {
    case: String,
    request_sha256: String,
    sections: BTreeMap<String, Value>,
}

fn directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/classes/druid/prepare")
}

/// The text a digest is taken of: tools/mage_prepare_goldens.py `canonical`.
fn canonical(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push('z'),
        Value::Bool(true) => out.push('t'),
        Value::Bool(false) => out.push('f'),
        Value::Number(number) => {
            let bits = number.as_f64().expect("a finite number").to_bits();
            out.push('n');
            out.push_str(&format!("{bits:016x}"));
        }
        Value::String(text) => out.push_str(&format!("s{}:{text}", text.len())),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                canonical(item, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for (i, key) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                canonical(&Value::String(key.clone()), out);
                out.push(':');
                canonical(&map[key], out);
            }
            out.push('}');
        }
    }
}

/// The engine's own SHA-256, which it keeps private to avoid a dependency.
use crate::sha256;

fn digest(value: &Value) -> String {
    let mut text = String::new();
    canonical(value, &mut text);
    sha256::hex(text.as_bytes())
}

fn label(section: &str, item: &Value) -> String {
    match section {
        "player.auras" | "target.auras" => item["label"].as_str().unwrap_or("?").to_string(),
        "effects" => item["kind"].as_str().unwrap_or("?").to_string(),
        _ => serde_json::to_string(&item["action_id"]).unwrap(),
    }
}

fn section<'a>(prepared: &'a Value, name: &str) -> &'a Value {
    match name {
        "player.spells" => &prepared["player"]["spells"],
        "player.auras" => &prepared["player"]["auras"],
        "target.auras" => &prepared["target"]["auras"],
        "effects" => &prepared["effects"],
        "player.major_cooldowns" => &prepared["player"]["major_cooldowns"],
        "player.stats" => &prepared["player"]["stats"],
        "player.pseudo_stats" => &prepared["player"]["pseudo_stats"],
        "player.mana" => &prepared["player"]["mana"],
        "player.energy" => &prepared["player"]["energy"],
        "player.health_at_reset" => &prepared["player"]["health_at_reset"],
        "melee" => &prepared["melee"],
        "player.talents" => &prepared["player"]["talents"],
        "encounter" => &prepared["encounter"],
        "unrepresented" => &prepared["unrepresented"],
        other => panic!("unknown golden section {other}"),
    }
}

/// What differs from the golden: one line per part.
fn differences(golden: &Golden, prepared: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if prepared["request_sha256"].as_str() != Some(golden.request_sha256.as_str()) {
        out.push("request digest".to_string());
    }
    for (name, expected) in &golden.sections {
        let actual = section(prepared, name);
        match expected {
            Value::String(want) => {
                if &digest(actual) != want {
                    out.push(format!("{name}: differs ({actual})"));
                }
            }
            Value::Array(items) => {
                let actual = actual.as_array().expect("a list section");
                if actual.len() != items.len() {
                    out.push(format!(
                        "{name}: {} items in Go, {} in Rust",
                        items.len(),
                        actual.len()
                    ));
                }
                for (want, got) in items.iter().zip(actual) {
                    if digest(got) != want[1].as_str().unwrap() {
                        out.push(format!(
                            "{name}: {} differs, Go labels it {}",
                            label(name, got),
                            want[0]
                        ));
                    }
                }
            }
            other => panic!("golden section {name} is {other}"),
        }
    }
    out
}

/// Every case prepared with the reference's rules (`Rules::GoReference`), where Rust departs
/// from it on purpose (hotfix push 113531's tree and rows), gives what the Go exporter wrote.
#[test]
fn every_druid_case_prepares_as_go_does() {
    let mut cases = 0;
    let mut failures = Vec::new();
    let mut entries: Vec<_> = fs::read_dir(directory()).unwrap().flatten().collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().to_string();
        let Some(case) = name.strip_suffix(".golden.json") else {
            continue;
        };
        cases += 1;
        let golden: Golden = serde_json::from_slice(&fs::read(entry.path()).unwrap()).unwrap();
        assert_eq!(golden.case, case);
        let request = fs::read(directory().join(format!("{case}.request.json"))).unwrap();
        let rules = forever_engine::Rules::GoReference;
        match forever_engine::prepare_json_with(&request, case, rules) {
            Ok(prepared) => {
                let diffs = differences(&golden, &prepared);
                if !diffs.is_empty() {
                    failures.push(format!("{case}:\n  {}", diffs.join("\n  ")));
                }
            }
            Err(err) => failures.push(format!("{case}: {err}")),
        }
    }
    assert!(cases >= 24, "the goldens are missing: {cases}");
    assert!(
        failures.is_empty(),
        "{} of {cases} differ from the Go exporter:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// A Restoration druid prepares in caster form with its heals, which Rust alone sims (the
/// healer sims in `tests/healers.rs`).
#[test]
fn a_restoration_druid_is_prepared_with_its_heals() {
    let request = fs::read(directory().join("cat.request.json")).unwrap();
    let mut value: Value = serde_json::from_slice(&request).unwrap();
    let player = &mut value["raid"]["parties"][0]["players"][0];
    player.as_object_mut().unwrap().remove("feralCatDruid");
    player["restorationDruid"] = serde_json::json!({"options": {"classOptions": {}}});
    // The fixture's talents in hotfix push 113531's order, which Forever's rules read.
    player["talentsString"] = serde_json::json!("050022-55000032023012125001-055");
    let prepared = forever_engine::prepare_json(&serde_json::to_vec(&value).unwrap(), "x")
        .expect("a Restoration druid is prepared");
    let heals = prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "heals")
        .expect("the heals are exported");
    // Every rank of Healing Touch, Rejuvenation, Regrowth and Tranquility.
    assert_eq!(heals["heals"].as_array().unwrap().len(), 11 + 11 + 9 + 4);
    // Onyxia logs contain spells across the floor, slope and full-power ranks.
    for (id, periodic_coefficient, direct_coefficient, share) in [
        (774, 0.2, 0.0, 0.1),       // Rejuvenation, learned at level 4
        (2090, 0.2, 0.0, 0.1),      // level 22
        (3627, 0.2, 0.0, 0.55),     // level 34
        (8910, 0.2, 0.0, 0.85),     // level 40
        (9839, 0.2, 0.0, 1.0),      // level 46
        (8941, 0.071, 0.286, 0.65), // Regrowth, learned at level 36
        (9750, 0.071, 0.286, 0.95), // level 42
        (9858, 0.071, 0.286, 1.0),  // level 60
    ] {
        let spell = prepared["player"]["spells"]
            .as_array()
            .unwrap()
            .iter()
            .find(|spell| spell["action_id"]["spell_id"] == id)
            .unwrap();
        let actual = spell["dot"]["bonus_coefficient"].as_f64().unwrap();
        assert!(
            (actual - periodic_coefficient * share).abs() < 1e-7,
            "{id}: {actual}"
        );
        let direct = spell["bonus_coefficient"].as_f64().unwrap();
        assert!(
            (direct - direct_coefficient * share).abs() < 1e-7,
            "{id}: {direct}"
        );
    }
}

/// A bear tanking the target is prepared with the target's swing at it; the fixture harness
/// compares the tanking fixtures with Go.
#[test]
fn a_tanking_bear_is_prepared_with_the_target_swing() {
    let request = fs::read(directory().join("bear.request.json")).unwrap();
    let mut value: Value = serde_json::from_slice(&request).unwrap();
    value["raid"]["tanks"] = serde_json::json!([{"type": "Player", "index": 0}]);
    // The fixture's talents in hotfix push 113531's order, which Forever's rules read.
    value["raid"]["parties"][0]["players"][0]["talentsString"] =
        serde_json::json!("-5500033212310212551-055");
    value["encounter"]["targets"][0]["tankIndex"] = serde_json::json!(0);
    let prepared = forever_engine::prepare_json(&serde_json::to_vec(&value).unwrap(), "x")
        .expect("a tanking bear is prepared");
    assert!(prepared["enemy"].is_object());
}

#[test]
fn healing_touch_scales_only_the_power_bonus_on_older_ranks() {
    use forever_engine::{prepare_json_with, Rules};

    let request = include_bytes!("../../../fixtures/healers/restoration-druid.request.json");
    let current = prepare_json_with(request, "rust", Rules::Forever).unwrap();
    let reference = prepare_json_with(request, "rust", Rules::GoReference).unwrap();
    let lower = prepare_json_with(
        include_bytes!("../../../fixtures/levels/restoration-druid-L30.request.json"),
        "rust",
        Rules::Forever,
    )
    .unwrap();
    let coefficient = |prepared: &Value, id: i32| {
        prepared["player"]["spells"]
            .as_array()
            .unwrap()
            .iter()
            .find(|spell| spell["action_id"]["spell_id"] == id)
            .unwrap()["bonus_coefficient"]
            .as_f64()
            .unwrap()
    };
    for (id, full, share) in [
        (5185, 0.429, 0.10),
        (5186, 0.571, 0.10),
        (5187, 0.714, 0.10),
        (5188, 0.857, 0.10),
        (5189, 1.0, 0.15),
        (6778, 1.0, 0.45),
        (8903, 1.0, 0.75),
        (9758, 1.0, 1.0),
        (9888, 1.0, 1.0),
        (9889, 1.0, 1.0),
    ] {
        let actual = coefficient(&current, id);
        assert!((actual - full * share).abs() < 1e-7, "spell {id}: {actual}");
        assert!((coefficient(&reference, id) - full).abs() < 1e-7);
    }
    // At 30 the ranks learned at 8 and 14 are 22 and 16 levels old.
    assert!((coefficient(&lower, 5186) - 0.571 * 0.75).abs() < 1e-7);
    assert!((coefficient(&lower, 5187) - 0.714).abs() < 1e-7);
    let touch = current["effects"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|effect| effect["heals"].as_array())
        .flatten()
        .find(|row| row["spell_id"] == 5188)
        .unwrap();
    assert_eq!(touch["direct"]["average"], 375.0);
}
