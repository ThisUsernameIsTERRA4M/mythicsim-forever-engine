//! A Forever item that refused real players' Quick Sims on 17 December 2026:
//!
//! - Lover's Guile (278965), "no item with id 278965" four times (three Retribution Paladin sims
//!   and one Subtlety Rogue sim): an item level 70 leather belt of plain stats from Wowhead's
//!   Forever tooltip of 18 December 2026 (118 Armor, +12 Strength, +21 Agility, +16 Stamina,
//!   "Improves your chance to hit by 1.2%"), checked against the Item row of client 1.60.1.71427
//!   (class 4, subclass 2, inventory type 6). Its "Reduces the hit chance of Charm effects against
//!   you by 5%" line changes nothing in a fight and is left out.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

#[path = "support/rogue_113483.rs"]
mod rogue_113483;

const LOVERS_GUILE: i64 = 278965;

const WAIST: usize = 7;

fn player(request: &mut Value) -> &mut Value {
    &mut request["raid"]["parties"][0]["players"][0]
}

/// The Combat Rogue fixture without buffs, with these items worn in place of the fixture's.
fn rogue(items: &[(usize, i64)]) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/forever-gaps/combat-rogue-self-casts-at-player.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(20);
    request["raid"]["buffs"] = json!({});
    request["raid"]["parties"][0]["buffs"] = json!({});
    let player = player(&mut request);
    player["buffs"] = json!({});
    let equipment = player["equipment"]["items"].as_array_mut().unwrap();
    equipment.resize(17, json!({}));
    for &(slot, id) in items {
        equipment[slot] = json!({ "id": id });
    }
    rogue_113483::forever_request(&mut request);
    request
}

fn prepare(request: &Value) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err}"))
}

fn run(request: &Value) -> Value {
    let value = prepare(request);
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    let player = result["raidMetrics"]["parties"][0]["players"][0].clone();
    assert!(player["dps"]["avg"].as_f64().unwrap() > 0.0);
    value
}

fn stat(prepared: &Value, name: &str) -> f64 {
    prepared["player"]["stats"][name].as_f64().unwrap_or(0.0)
}

#[test]
fn lovers_guile_prepares_with_its_tooltip_stats() {
    let without = prepare(&rogue(&[(WAIST, 0)]));
    let with = run(&rogue(&[(WAIST, LOVERS_GUILE)]));
    // Strength, Agility and Stamina pass through the character's percent bonuses; armor and hit
    // do not (Agility also adds armor, so armor is checked from below).
    assert!((12.0..14.0).contains(&(stat(&with, "Strength") - stat(&without, "Strength"))));
    assert!((21.0..24.0).contains(&(stat(&with, "Agility") - stat(&without, "Agility"))));
    assert!((16.0..18.0).contains(&(stat(&with, "Stamina") - stat(&without, "Stamina"))));
    assert!(stat(&with, "Armor") - stat(&without, "Armor") >= 118.0);
    assert_eq!(
        stat(&with, "MeleeHitRating") - stat(&without, "MeleeHitRating"),
        12.0
    );
}
