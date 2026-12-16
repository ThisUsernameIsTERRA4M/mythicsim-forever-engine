//! Under `--rotation-stats` the player's metrics say what gave the mana in each mana row
//! (`manaBreakdown`): the abilities that triggered a proc such as Judgement of Wisdom, and the
//! items, buffs, consumables and talents behind the regeneration while casting (MythicSim
//! Discord, December 2026, WizardXeze). The list only reads what the fight did, so nothing
//! simulated changes and no part adds up to more than its row.

use forever_engine::{
    contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const PLAYER: &str = "/raidMetrics/parties/0/players/0";

/// The mana the raid's Judgement of Wisdom gives.
const JUDGEMENT_OF_WISDOM: i64 = 20355;

/// The breakdown's id for Spirit out of casting, beside the engine's tags 1 and 2.
fn spirit() -> Value {
    json!({ "otherId": "OtherActionManaRegen", "tag": 3 })
}

fn read(file: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn prepare(request: &Value) -> Value {
    let mut prepared =
        prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    prepared["sim"]["iterations"] = json!(200);
    prepared
}

/// The result before and after the adapter's additions.
fn run(prepared: Value) -> (Value, Value) {
    let prepared: PreparedV2 = serde_json::from_value(prepared).unwrap();
    let mut report = simulate_prepared(&prepared).unwrap();
    let plain = report.result.clone();
    assert!(report.add_rotation_stats());
    (plain, report.result)
}

fn player(result: &Value) -> &Value {
    result.pointer(PLAYER).unwrap()
}

fn mana_row<'a>(result: &'a Value, id: &Value) -> &'a Value {
    player(result)["resources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["type"] == "ResourceTypeMana" && row["id"] == *id)
        .unwrap_or_else(|| panic!("no mana row {id}"))
}

fn breakdown(result: &Value) -> &[Value] {
    player(result)["manaBreakdown"].as_array().unwrap()
}

fn parts<'a>(result: &'a Value, source: &Value) -> &'a [Value] {
    breakdown(result)
        .iter()
        .find(|row| row["source"] == *source)
        .unwrap_or_else(|| panic!("no breakdown of {source}"))["parts"]
        .as_array()
        .unwrap()
}

fn sum(parts: &[Value], key: &str) -> f64 {
    parts.iter().map(|part| part[key].as_f64().unwrap()).sum()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * a.abs().max(b.abs()).max(1.0)
}

/// Every breakdown's parts add up to its row.
fn assert_whole(result: &Value) {
    for row in breakdown(result) {
        let (source, parts) = (&row["source"], row["parts"].as_array().unwrap());
        let resource = mana_row(result, source);
        for key in ["gain", "actualGain"] {
            let (listed, whole) = (sum(parts, key), resource[key].as_f64().unwrap_or(0.0));
            assert!(close(listed, whole), "{source} {key}: {listed} of {whole}");
        }
    }
}

#[test]
fn judgement_of_wisdom_lists_the_abilities_that_triggered_it() {
    let request = read("fixtures/proc-triggers/retribution-paladin.request.json");
    let (plain, mut result) = run(prepare(&request));
    assert!(player(&plain).get("manaBreakdown").is_none());

    let source = json!({ "spellId": JUDGEMENT_OF_WISDOM });
    let listed = parts(&result, &source);
    assert!(listed.len() > 2, "{listed:?}");
    // One proc, one gain: the triggers hold every event of the row.
    let events: i64 = listed.iter().map(|p| p["events"].as_i64().unwrap()).sum();
    assert_eq!(mana_row(&result, &source)["events"], json!(events));
    assert_whole(&result);
    // A set bonus has no ID of its own, so it carries its name.
    let casting = parts(
        &result,
        &json!({ "otherId": "OtherActionManaRegen", "tag": 1 }),
    );
    assert!(
        casting.iter().any(|part| part["name"]
            .as_str()
            .is_some_and(|name| name.ends_with("3P"))),
        "{casting:?}"
    );

    // The breakdown is the only thing it adds to the rows it reads.
    let after = result.pointer_mut(PLAYER).unwrap().as_object_mut().unwrap();
    after.remove("manaBreakdown");
    assert_eq!(after["resources"], player(&plain)["resources"]);
    assert_eq!(after["dps"], player(&plain)["dps"]);
    assert_eq!(after["actions"], player(&plain)["actions"]);
}

#[test]
fn regeneration_lists_its_items_buffs_consumables_and_talents() {
    // The sources change no mana: without them in the prepared input the rows are the same.
    let mut request = read("fixtures/healers/holy-priest.request.json");
    // Brilliant Mana Oil, by its imbue's spell.
    let priest = &mut request["raid"]["parties"][0]["players"][0];
    priest["consumables"]["mhImbueId"] = json!(25123);
    let prepared = prepare(&request);
    let sources = prepared["player"]["mana_regen_sources"].clone();
    let mut without = prepared.clone();
    without["player"]
        .as_object_mut()
        .unwrap()
        .remove("mana_regen_sources");
    let ((plain, result), (plain_without, _)) = (run(prepared), run(without));
    assert_eq!(plain, plain_without);

    let oil = json!({ "item_id": 20748 });
    let named = |id: &Value| {
        sources
            .as_array()
            .unwrap()
            .iter()
            .find(|source| source["action_id"] == *id)
            .unwrap_or_else(|| panic!("no {id} in {sources}"))
    };
    assert_eq!(named(&oil)["mp5"], json!(15.0));
    // Meditation lets a share of the Spirit regeneration continue.
    assert!(named(&json!({ "spell_id": 14521 }))["casting"].as_f64() > Some(0.0));

    let casting = json!({ "otherId": "OtherActionManaRegen", "tag": 1 });
    let listed = parts(&result, &casting);
    for id in [json!({ "itemId": 20748 }), json!({ "spellId": 14521 })] {
        assert!(listed.iter().any(|part| part["id"] == id), "{listed:?}");
    }
    assert!(listed.iter().all(|part| part["id"] != spirit()));
    let idle = json!({ "otherId": "OtherActionManaRegen", "tag": 2 });
    assert!(parts(&result, &idle)
        .iter()
        .any(|part| part["id"] == spirit()));
    assert_whole(&result);
}

#[test]
fn the_reference_rules_write_no_sources() {
    let request = read("tests/classes/mage/prepare/arcane.request.json");
    let prepared =
        prepare_json_with(request.to_string().as_bytes(), "go", Rules::GoReference).unwrap();
    assert!(prepared["player"].get("mana_regen_sources").is_none());
}
