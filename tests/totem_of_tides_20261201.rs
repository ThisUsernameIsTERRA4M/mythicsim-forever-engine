//! Totem of Tides (22345) under Forever's rules (1 December 2026): "Equip: Reduces the Mana cost
//! of Riptide by 5%." A production Restoration Shaman wearing it was refused with "no item with
//! id 22345" (fixtures/totem-of-tides). Its row is a client item row and its equip spell (27797)
//! a -5% cost modifier on Riptide's class mask.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn request() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/totem-of-tides/restoration-shaman-totem-of-tides.request.json");
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

/// Mana spent per Riptide cast (408521 and its Forever ranks) in one run.
fn riptide_cost(request: &Value) -> f64 {
    let value = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    let prepared: PreparedV2 = serde_json::from_value(value).unwrap();
    check_prepared(&prepared).unwrap_or_else(|error| panic!("{error:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    let player = &result["raidMetrics"]["parties"][0]["players"][0];
    let (mut mana, mut casts) = (0.0, 0.0);
    for resource in player["resources"].as_array().unwrap() {
        let id = resource["id"]["spellId"].as_i64().unwrap_or(0);
        if [408521, 1239242, 1239243].contains(&id) && resource["type"] == "ResourceTypeMana" {
            mana += -resource["gain"].as_f64().unwrap();
            casts += resource["events"].as_f64().unwrap();
        }
    }
    assert!(casts > 0.0, "Riptide is cast");
    mana / casts
}

#[test]
fn totem_of_tides_prepares_and_cuts_riptides_cost_by_five_percent() {
    let worn = request();
    let mut bare = worn.clone();
    let ranged = &mut bare["raid"]["parties"][0]["players"][0]["equipment"]["items"][16];
    assert_eq!(ranged["id"], json!(22345));
    *ranged = json!({});
    let (with, without) = (riptide_cost(&worn), riptide_cost(&bare));
    // The fixture's Tidal Focus (5/5) already takes 10% off in the same additive cost percentage,
    // so the base cost is `without / 0.90` and the totem takes another 5% of it.
    let base = without / 0.90;
    assert!(
        (with - (without - 0.05 * base)).abs() < 1e-9,
        "Riptide costs {with} with the totem and {without} without"
    );
}
