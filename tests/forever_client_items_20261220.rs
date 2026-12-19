//! Destructive Bindings (278948), an item level 72 leather wrist the live Forever client added in
//! hotfix push 17056164 of 19 December 2026 (ItemSparse and Item rows for build 1.60.1.71542:
//! class 4, subclass 2, inventory type 9, item level 72, required level 60). Its stats are those
//! of Wowhead's Forever tooltip of 20 December 2026: 94 Armor, +12 Strength, +11 Agility,
//! +11 Stamina, "Improves your chance to hit by 1.1%" and "Increases your attack speed and casting
//! speed by 1.1%". Before this row a sim wearing it was refused ("no item with id 278948").
//!
//! The test dresses the Combat Rogue of `fixtures/forever-gaps` in the wrist and reads what it
//! adds over the empty slot.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

#[path = "support/rogue_113483.rs"]
mod rogue_113483;

const DESTRUCTIVE_BINDINGS: i64 = 278948;

const WRIST: usize = 5;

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
fn destructive_bindings_prepares_with_its_tooltip_stats() {
    let without = prepare(&rogue(&[(WRIST, 0)]));
    let with = run(&rogue(&[(WRIST, DESTRUCTIVE_BINDINGS)]));
    // Strength, Agility and Stamina pass through the character's percent bonuses; armor and hit
    // do not (Agility also adds armor, so armor is checked from below).
    assert!((12.0..14.0).contains(&(stat(&with, "Strength") - stat(&without, "Strength"))));
    assert!((11.0..13.0).contains(&(stat(&with, "Agility") - stat(&without, "Agility"))));
    assert!((11.0..13.0).contains(&(stat(&with, "Stamina") - stat(&without, "Stamina"))));
    assert!(stat(&with, "Armor") - stat(&without, "Armor") >= 94.0);
    assert_eq!(
        stat(&with, "MeleeHitRating") - stat(&without, "MeleeHitRating"),
        11.0
    );
}

/// The 1.1% attack and casting speed multiplies the wearer's melee and cast speed, and the 1.1%
/// hit is 1.1 points of melee and spell hit.
#[test]
fn destructive_bindings_speeds_attacks_and_casts_by_1_1_percent() {
    let without = prepare(&rogue(&[(WRIST, 0)]));
    let with = prepare(&rogue(&[(WRIST, DESTRUCTIVE_BINDINGS)]));
    let speed = |prepared: &Value, path: [&str; 2]| prepared[path[0]][path[1]].as_f64().unwrap();
    let melee = ["melee", "melee_speed_multiplier"];
    assert_eq!(speed(&without, melee), 1.0);
    assert_eq!(speed(&with, melee), 1.011);
    let cast = |prepared: &Value| {
        prepared["player"]["pseudo_stats"]["cast_speed_multiplier"]
            .as_f64()
            .unwrap()
    };
    assert_eq!(cast(&without), 1.0);
    assert_eq!(cast(&with), 1.011);
    for hit in ["PhysicalHitPercent", "SpellHitPercent"] {
        let gained = stat(&with, hit) - stat(&without, hit);
        assert!((gained - 1.1).abs() < 1e-9, "{hit}: {gained}");
    }
}
