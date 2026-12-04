//! A levelling Mage whose spellbook has no Blizzard runs its AoE rotation without it (5 December
//! 2026).
//!
//! A level 20 Frost Mage that had not trained Blizzard sims 5 targets; the preset's line casts
//! Blizzard's top rank (10187) at 4 or more targets. Preparation names, for a rank the character
//! does not know, the highest known rank of the same name, and Blizzard's tick (1279976) is also
//! named "Blizzard", "Rank 1". So the rotation pressed the tick: no cost, no cast time, no
//! cooldown, ready again at once, and the run ended in the rotation's infinite loop panic (a
//! MythicSim Quick Sim on 4 December 2026). A rank the trainer teaches now stands only for a rank
//! the player learns or a spell the rotation can press, never another spell's tick.
//!
//! The fixture is that player's request, name removed.

use forever_engine::contracts::prepared_v2::PreparedV2;
use forever_engine::{prepare_json_with, prepared_refusals, simulate_prepared, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

const FIXTURE: &str = "fixtures/levels/frost-mage-L20-no-blizzard-5-targets.request.json";
const BLIZZARD_RANK_1: i64 = 10;
const BLIZZARD_RANK_6: i64 = 10187;
const BLIZZARD_TICK_RANK_1: i64 = 1_279_976;
const FROSTBOLT_RANK_3: i64 = 837;

fn request() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn book(request: &Value) -> Vec<i64> {
    request["raid"]["parties"][0]["players"][0]["knownSpells"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_i64)
        .collect()
}

/// Every spell id the prepared rotation names, at any depth.
fn rotation_ids(value: &Value, ids: &mut Vec<i64>) {
    match value {
        Value::Object(map) => {
            for (key, field) in map {
                if key == "spellId" {
                    if let Some(id) = field.as_i64() {
                        ids.push(id);
                        continue;
                    }
                }
                rotation_ids(field, ids);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| rotation_ids(item, ids)),
        _ => {}
    }
}

#[test]
fn the_rotation_never_names_blizzards_tick() {
    let request = request();
    assert!(!book(&request).contains(&BLIZZARD_RANK_1));
    let prepared = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("prepares: {err}"));
    let mut ids = Vec::new();
    rotation_ids(&prepared["player"]["rotation"], &mut ids);
    assert!(!ids.is_empty(), "the prepared player has a rotation");
    assert!(
        !ids.contains(&BLIZZARD_TICK_RANK_1),
        "the rotation names Blizzard's tick: {ids:?}"
    );
    assert!(ids.contains(&BLIZZARD_RANK_6), "{ids:?}");
}

#[test]
fn an_untrained_blizzard_is_left_out_and_the_fight_runs() {
    let mut request = request();
    request["simOptions"]["iterations"] = json!(20);
    let prepared = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("prepares: {err}"));
    let typed: PreparedV2 = serde_json::from_value(prepared).unwrap();
    let refusals = prepared_refusals(&typed);
    assert!(refusals.is_empty(), "gate refusals: {refusals:?}");
    let result = simulate_prepared(&typed).unwrap().result;
    let player = &result["raidMetrics"]["parties"][0]["players"][0];
    let casts = |id: i64| -> f64 {
        player["actions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|action| action["id"]["spellId"].as_i64() == Some(id))
            .flat_map(|action| action["targets"].as_array().into_iter().flatten())
            .map(|target| target["casts"].as_f64().unwrap_or(0.0))
            .sum()
    };
    for id in [BLIZZARD_RANK_1, BLIZZARD_RANK_6, BLIZZARD_TICK_RANK_1] {
        assert_eq!(casts(id), 0.0, "casts of {id}");
    }
    assert!(casts(FROSTBOLT_RANK_3) > 0.0);
    assert!(player["dps"]["avg"].as_f64().unwrap() > 0.0);
}
