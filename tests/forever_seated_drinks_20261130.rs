//! Off hands whose on-use is a seated drink, under Forever's rules (30 November 2026): Skum's
//! Bucket (273137), Bael'dun Tankard (286541) and Lapidis Tankard of Tidesippe (4696). Each live
//! Forever tooltip says "Must remain seated while drinking.", so in a fight the drink restores
//! nothing: the item keeps its stats and registers no on-use. The reference drinks it on cooldown.

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

const SKUMS_BUCKET: i64 = 273137;
const BAELDUN_TANKARD: i64 = 286541;
const LAPIDIS_TANKARD: i64 = 4696;
/// The Shadow Priest's two-hand staff (Ironbark Staff), taken out to free the off hand.
const STAFF: i64 = 20220;

fn holding(off_hand: i64) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/forever-gaps/shadow-priest-chastise.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(100);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    let equipment = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap();
    let before = equipment.len();
    equipment.retain(|item| item["id"].as_i64() != Some(STAFF));
    assert_eq!(equipment.len(), before - 1, "the fixture wears the staff");
    equipment.push(json!({ "id": off_hand }));
    request
}

fn prepare(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"))
}

/// Whether the player has a spell that is this item's action (its on-use).
fn has_item_action(prepared: &Value, item: i64) -> bool {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .any(|spell| spell["action_id"]["item_id"].as_i64() == Some(item))
}

fn stat(prepared: &Value, name: &str) -> f64 {
    prepared["player"]["stats"][name].as_f64().unwrap_or(0.0)
}

#[test]
fn seated_drinks_register_no_on_use_under_forevers_rules() {
    for item in [SKUMS_BUCKET, BAELDUN_TANKARD, LAPIDIS_TANKARD] {
        let forever = prepare(&holding(item), Rules::Forever);
        assert!(!has_item_action(&forever, item), "{item} drinks in a fight");
    }
}

#[test]
fn the_reference_drinks_them_on_cooldown() {
    for item in [SKUMS_BUCKET, BAELDUN_TANKARD, LAPIDIS_TANKARD] {
        let reference = prepare(&holding(item), Rules::GoReference);
        assert!(
            has_item_action(&reference, item),
            "{item} has no on-use in the reference"
        );
    }
}

#[test]
fn a_seated_drink_keeps_its_stats() {
    // Lapidis Tankard: +5 Intellect, +16 Spirit, -15 Agility, against the same priest with the
    // off hand empty. The sheet scales each a little, as it does any gear stat.
    let with = prepare(&holding(LAPIDIS_TANKARD), Rules::Forever);
    let mut empty = holding(LAPIDIS_TANKARD);
    empty["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap()
        .retain(|item| item["id"].as_i64() != Some(LAPIDIS_TANKARD));
    let without = prepare(&empty, Rules::Forever);
    let spirit = stat(&with, "Spirit") - stat(&without, "Spirit");
    let intellect = stat(&with, "Intellect") - stat(&without, "Intellect");
    let agility = stat(&with, "Agility") - stat(&without, "Agility");
    assert!((16.0..=19.0).contains(&spirit), "Spirit {spirit}");
    assert!((5.0..6.0).contains(&intellect), "Intellect {intellect}");
    assert!((-18.0..=-15.0).contains(&agility), "Agility {agility}");
}
