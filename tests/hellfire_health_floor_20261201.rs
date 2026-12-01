//! Forever's `hellfire_health_floor` (1 December 2026): Hellfire burns the Warlock's own health
//! bar and never kills, and Life Tap's cost is left to the raid's healing. A player's back to back
//! Hellfire rotation on five targets kept channelling with the Warlock at 0 health for whole
//! fights (about 208 self damage a second against about 4,900 health). The reference keeps the
//! Go behaviour (tests/classes/warlock/area.rs `hellfire_keeps_channelling_at_low_health`).

use forever_engine::{contracts::prepared_v2::PreparedV2, simulate_prepared};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn fixture(case: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("fixtures/mage/prepared-v2/{case}.prepared.json"));
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn first_fight_log(mut value: Value, floor: bool) -> String {
    value["player"]["hellfire_health_floor"] = json!(floor);
    value["sim"]["iterations"] = json!(1);
    value["sim"]["debug_first_iteration"] = json!(true);
    let prepared: PreparedV2 = serde_json::from_value(value).unwrap();
    let report = simulate_prepared(&prepared).unwrap();
    report.result["logs"].as_str().unwrap().to_string()
}

/// Health before and after each Hellfire burn, from the log's `(old --> new)`.
fn burns(logs: &str) -> Vec<(f64, f64)> {
    logs.lines()
        .filter(|line| line.contains("Spent 210.000 health from {OtherID: 9}"))
        .map(|line| {
            let inner = &line[line.rfind('(').unwrap() + 1..line.rfind(')').unwrap()];
            let (old, new) = inner.split_once(" --> ").unwrap();
            (old.parse().unwrap(), new.parse().unwrap())
        })
        .collect()
}

#[test]
fn hellfire_stops_before_a_tick_would_kill() {
    let logs = first_fight_log(fixture("affliction-warlock-hellfire"), true);
    let burns = burns(&logs);
    assert!(!burns.is_empty(), "{logs}");
    for (old, new) in &burns {
        assert!(
            *old > 210.0,
            "a burn the health could not survive: {old} {logs}"
        );
        assert!(*new > 0.0, "{logs}");
    }
    // Every tick dealt is paid for, and none is dealt once the bar cannot pay.
    let ticks = logs
        .lines()
        .filter(|line| line.contains("[Target 1] {SpellID: 11684} tick"))
        .count();
    assert_eq!(ticks, burns.len(), "{logs}");
}

#[test]
fn the_reference_still_channels_past_zero() {
    let logs = first_fight_log(fixture("affliction-warlock-hellfire"), false);
    assert!(burns(&logs).iter().any(|(_, new)| *new == 0.0), "{logs}");
}

#[test]
fn the_floor_ends_the_channel_and_hellfire_is_not_cast_again() {
    let logs = first_fight_log(fixture("affliction-warlock-hellfire"), true);
    let lines: Vec<&str> = logs.lines().collect();
    let last_burn = lines
        .iter()
        .rposition(|line| line.contains("Spent 210.000 health from {OtherID: 9}"))
        .expect("Hellfire burns");
    let after = &lines[last_burn + 1..];
    assert!(
        !after
            .iter()
            .any(|line| line.contains("{SpellID: 11684}") && line.contains("Casting")),
        "{logs}"
    );
}
