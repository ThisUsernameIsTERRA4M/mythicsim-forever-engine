//! The fight's area type, as a request states it (`encounter.areaTypes`), reaching an on-use
//! effect whose amount and duration change with the terrain.
//!
//! Golden Banana (270226) uses Monkey Business (1287571). The client rows wago.tools serves
//! (`product=wowf`, build 1.60.1.71309, read on 7 December 2026): ItemEffect 231489 is an on use
//! (trigger type 0) of 1287571 with a 300000 ms cooldown and the 15000 ms category cooldown of
//! category 1141. Its one SpellEffect, 1305175, is an Apply Aura of Mod Stat (aura 29) for all
//! stats (misc -1) of 16, and SpellMisc gives DurationIndex 8, 15 sec. Spell's description reads
//! "Increases all attributes by $s1 for $d. Effect and duration are doubled in Forest and
//! Grassland areas." No row carries the doubling itself, so the store's override gives the spell
//! AreaBonusGroups [9161] (the group Forest and Grassland spells require, Grovewalker 1306076)
//! with both multipliers at 2 (`spelldata::area`).
//!
//! The request is the Affliction Warlock of
//! `fixtures/mage/prepared-v2/affliction-warlock-golden-banana.request.json`, which wears it.

use forever_engine::{check_prepared, contracts::prepared_v2::PreparedV2, prepare_json};
use serde_json::{json, Value};
use std::{fs, path::Path};

const GOLDEN_BANANA: i64 = 270226;

fn request() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/mage/prepared-v2/affliction-warlock-golden-banana.request.json");
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn prepared(request: &Value) -> Value {
    let value = prepare_json(request.to_string().as_bytes(), "rust")
        .unwrap_or_else(|err| panic!("{err}"));
    let gated: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&gated).unwrap_or_else(|err| panic!("{err:?}"));
    value
}

fn in_area(areas: Value) -> Value {
    let mut request = request();
    request["encounter"]["areaTypes"] = areas;
    prepared(&request)
}

/// The Monkey Business aura's duration in seconds and the stats its gain line grants.
fn monkey_business(prepared: &Value) -> (f64, String) {
    let aura = prepared["player"]["auras"]
        .as_array()
        .unwrap()
        .iter()
        .find(|aura| aura["action_id"]["item_id"] == GOLDEN_BANANA)
        .expect("Golden Banana's aura");
    let effect = prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["item_id"] == GOLDEN_BANANA)
        .expect("Golden Banana's effect");
    (
        aura["duration_ns"].as_f64().unwrap() / 1e9,
        effect["gain_log"].as_str().unwrap().to_string(),
    )
}

fn grants(amount: u32) -> String {
    let each = format!("{amount}.000");
    format!(
        "Gained {{\"Strength\": {each},\"Agility\": {each},\"Stamina\": {each},\"Intellect\": {each},\"Spirit\": {each},}} from {{ItemID: {GOLDEN_BANANA}}}."
    )
}

/// With no area, the row's 16 to every stat for 15 sec.
#[test]
fn no_area_is_the_rows_value() {
    let (seconds, gain) = monkey_business(&prepared(&request()));
    assert_eq!(seconds, 15.0);
    assert_eq!(gain, grants(16));
}

/// In a Forest and Grassland area both double: 32 to every stat for 30 sec.
#[test]
fn forest_and_grassland_doubles_amount_and_duration() {
    let (seconds, gain) = monkey_business(&in_area(json!(["AreaTypeForestGrassland"])));
    assert_eq!(seconds, 30.0);
    assert_eq!(gain, grants(32));
}

/// Any other area, and the unknown one, leave it at the row's value; a list holding Forest and
/// Grassland among others doubles it once.
#[test]
fn only_forest_and_grassland_counts() {
    for area in [
        "AreaTypeUnknown",
        "AreaTypeMountainous",
        "AreaTypeSnowy",
        "AreaTypeVolcanic",
        "AreaTypeStrongholdsCities",
    ] {
        let (seconds, gain) = monkey_business(&in_area(json!([area])));
        assert_eq!((seconds, gain), (15.0, grants(16)), "{area}");
    }
    let (seconds, gain) = monkey_business(&in_area(json!([
        "AreaTypeHaunted",
        "AreaTypeForestGrassland",
        "AreaTypeStrongholdsCities"
    ])));
    assert_eq!((seconds, gain), (30.0, grants(32)));
}

/// A request without the field prepares exactly as one with an empty list: the default fight is
/// in no area.
#[test]
fn an_empty_list_is_no_area() {
    let mut plain = prepared(&request());
    let mut empty = in_area(json!([]));
    for value in [&mut plain, &mut empty] {
        value.as_object_mut().unwrap().remove("request_sha256");
    }
    assert_eq!(plain, empty);
}
