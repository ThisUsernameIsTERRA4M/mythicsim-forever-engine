//! Forever gear that refused a real player's sim on 5 December 2026:
//!
//! - "no item with id 1513", a level 60 Retribution Paladin's Quick Sim: Old Greatsword, a grey
//!   two-hand sword of item level 14, 16 to 25 damage at speed 3.60 and no other line. Its
//!   ItemSparse row is readable (client 1.60.1.71346) and agrees with its Wowhead Forever tooltip.
//!   `tools/rust_client_items.py` left it out because its name reads as development data (`^old`),
//!   so it joins REAL_ITEMS beside Old Leather Jacket.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const OLD_GREATSWORD: i64 = 1513;
const PALADIN: &str = "fixtures/forever-gaps/retribution-paladin-old-greatsword.request.json";

fn request() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(PALADIN);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(20);
    request
}

#[test]
fn the_paladin_swings_the_old_greatsword() {
    let request = request();
    let items = &request["raid"]["parties"][0]["players"][0]["equipment"]["items"];
    assert!(
        items
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["id"] == OLD_GREATSWORD),
        "the fixture wears Old Greatsword"
    );

    let prepared = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err}"));
    let main_hand = &prepared["melee"]["main_hand"];
    assert_eq!(main_hand["base_damage_min"].as_f64(), Some(16.0));
    assert_eq!(main_hand["base_damage_max"].as_f64(), Some(25.0));
    assert_eq!(main_hand["swing_speed"].as_f64(), Some(3.6));
    // A two-hand weapon's normalized speed.
    assert_eq!(main_hand["normalized_swing_speed"].as_f64(), Some(3.3));

    let prepared: PreparedV2 = serde_json::from_value(prepared).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    let dps = result["raidMetrics"]["parties"][0]["players"][0]["dps"]["avg"]
        .as_f64()
        .unwrap();
    assert!(dps > 0.0);
}
