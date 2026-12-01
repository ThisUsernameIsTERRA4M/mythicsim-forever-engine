//! A tanking Feral Bear's Manual Crowd Pummeler opener into a one-hander and a held off hand
//! item (a production Best Gear, 30 November 2026, fixtures/druid-off-hand-swap). The gate
//! refused every off hand swap while the target swings at the player, because the target's
//! swings read the player's block from tables the reset's shield built. A Druid wears no shield,
//! so the swap leaves those tables alone: it passes the gate and the swap happens in the fight.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn prepared() -> PreparedV2 {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/druid-off-hand-swap/feral-bear-druid-pummeler-tome.request.json");
    let value: Value = prepare_json_with(&fs::read(path).unwrap(), "rust", Rules::Forever).unwrap();
    serde_json::from_value(value).unwrap()
}

#[test]
fn a_tanking_druids_off_hand_swap_passes_the_gate() {
    let prepared = prepared();
    assert!(prepared.enemy.is_some(), "the target swings at the player");
    check_prepared(&prepared).unwrap_or_else(|error| panic!("{error:?}"));
}

#[test]
fn the_druid_swaps_to_the_weapon_and_the_tome() {
    let mut value = serde_json::to_value(prepared()).unwrap();
    value["sim"]["iterations"] = json!(1);
    value["sim"]["debug_first_iteration"] = json!(true);
    let prepared: PreparedV2 = serde_json::from_value(value).unwrap();
    let report = simulate_prepared(&prepared).unwrap();
    let logs = report.result["logs"].as_str().unwrap();
    assert!(
        logs.contains("Item Swap to set Swap1"),
        "the opener swaps to the own weapons"
    );
    let player = &report.result["raidMetrics"]["parties"][0]["players"][0];
    assert!(player["dps"]["avg"].as_f64().unwrap() > 0.0);
}
