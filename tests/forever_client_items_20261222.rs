//! Two pieces the live Forever game added with the hotfixes of 20 and 21 December 2026. Neither
//! has a readable ItemSparse row for build 1.60.1.71542, so their stats are those of Wowhead's
//! Forever tooltips of 22 December 2026.
//!
//! Armplates of Dominion (278685): item level 75, required level 60, plate wrist, 370 Armor,
//! +23 Strength, +10 Stamina and "Reduces chance to be Dodged or Parried by 1.1%".
//!
//! Doomwarden Spaulders (278987): item level 72, required level 60, leather shoulder, 161 Armor,
//! +17 Strength, +24 Stamina, "Increased Defense +9" and "Reduces chance to be Dodged or Parried
//! by 1.2%".
//!
//! Neither has another effect. Before these rows a sim wearing one was refused ("no item with
//! id"). The tests dress the Combat Rogue of `fixtures/forever-gaps` in each item and read what
//! it adds over the empty slot.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

#[path = "support/rogue_113483.rs"]
mod rogue_113483;

const ARMPLATES_OF_DOMINION: i64 = 278685;

const WRIST: usize = 5;

const DOOMWARDEN_SPAULDERS: i64 = 278987;

const SHOULDER: usize = 2;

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
fn armplates_of_dominion_prepares_with_its_tooltip_stats() {
    let without = prepare(&rogue(&[(WRIST, 0)]));
    let with = run(&rogue(&[(WRIST, ARMPLATES_OF_DOMINION)]));
    // Strength and Stamina pass through the character's percent bonuses; armor and the
    // dodged or parried line do not.
    assert!((23.0..26.0).contains(&(stat(&with, "Strength") - stat(&without, "Strength"))));
    assert!((10.0..12.0).contains(&(stat(&with, "Stamina") - stat(&without, "Stamina"))));
    assert_eq!(stat(&with, "Agility"), stat(&without, "Agility"));
    assert_eq!(stat(&with, "Armor") - stat(&without, "Armor"), 370.0);
    assert_eq!(
        stat(&with, "ExpertiseRating") - stat(&without, "ExpertiseRating"),
        11.0
    );
}

#[test]
fn doomwarden_spaulders_prepares_with_its_tooltip_stats() {
    let without = prepare(&rogue(&[(SHOULDER, 0)]));
    let with = run(&rogue(&[(SHOULDER, DOOMWARDEN_SPAULDERS)]));
    assert!((17.0..19.0).contains(&(stat(&with, "Strength") - stat(&without, "Strength"))));
    assert!((24.0..27.0).contains(&(stat(&with, "Stamina") - stat(&without, "Stamina"))));
    assert_eq!(stat(&with, "Agility"), stat(&without, "Agility"));
    assert_eq!(stat(&with, "Armor") - stat(&without, "Armor"), 161.0);
    assert_eq!(
        stat(&with, "ExpertiseRating") - stat(&without, "ExpertiseRating"),
        12.0
    );
    assert_eq!(
        stat(&with, "DefenseRating") - stat(&without, "DefenseRating"),
        9.0
    );
}

/// The level 60 Forever tooltip (bonus=0) and gear planner on 23 December 2026
/// both list fixed stats for Warleader's Leggings. The previous tooltip showed
/// only armor. Compare the base item with an empty leg slot on a plate wearer.
#[test]
fn warleaders_leggings_prepares_with_its_fixed_stats() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/mage/prepared-v2/board-warrior-20261126.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(20);
    player(&mut request)["buffs"] = json!({});
    let legs = &mut player(&mut request)["equipment"]["items"][8];
    assert_eq!(legs["id"], 15062);
    *legs = json!({});
    let without = prepare(&request);
    player(&mut request)["equipment"]["items"][8] = json!({ "id": 14867 });
    let with = run(&request);
    for (name, amount) in [("Strength", 15.0), ("Agility", 7.0), ("Stamina", 18.0)] {
        assert_eq!(stat(&with, name) - stat(&without, name), amount, "{name}");
    }
    // Agility also contributes two armor per point.
    assert_eq!(stat(&with, "Armor") - stat(&without, "Armor"), 515.0 + 14.0);
}
