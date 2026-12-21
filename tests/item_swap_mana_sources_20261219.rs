//! An item swap whose sets differ in what gives the mana regeneration (a swap weapon with MP5, as
//! a Retribution Paladin's Manual Crowd Pummeler opener over a weapon with MP5 has) changes the
//! prepared player's `mana_regen_sources`. That list is for the results only (the mana breakdown
//! under `--rotation-stats`), so the gate takes the change, and the breakdown credits a source
//! only one set has while that set is worn. Before this, seven MythicSim sims of 17 and 18
//! December 2026 were refused ("an item swap changes /player/mana_regen_sources").

use forever_engine::{contracts::prepared_v2::PreparedV2, prepared_coverage, simulate_prepared};
use serde_json::{json, Value};
use std::{fs, path::Path};

const PLAYER: &str = "/raidMetrics/parties/0/players/0";

fn fixture() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/mage/prepared-v2/mcp-retribution-paladin.prepared.json");
    let mut value: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    value["sim"]["iterations"] = json!(200);
    value
}

fn wisdom() -> Value {
    json!({"action_id": {"spell_id": 25918, "tag": -1}, "mp5": 40.0})
}

/// The fixture with Blessing of Wisdom at the reset, a weapon's 7 MP5 only on the Pummeler set
/// (`pull`) and a weapon's 5 MP5 only on the swapped set (`swapped`).
fn with_sources(pull: bool, swapped: bool) -> Value {
    let mut value = fixture();
    let pull_weapon = json!({"action_id": {"item_id": 11111}, "mp5": 7.0});
    let swap_weapon = json!({"action_id": {"item_id": 23455}, "mp5": 5.0});
    let mut reset = vec![wisdom()];
    let mut worn = vec![wisdom()];
    if pull {
        reset.push(pull_weapon);
    }
    if swapped {
        worn.push(swap_weapon);
    }
    value["player"]["mana_regen_sources"] = json!(reset);
    let swap = value["effects"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|effect| effect["kind"] == "item_swap")
        .unwrap();
    swap["swapped"]
        .as_array_mut()
        .unwrap()
        .push(json!({"path": "/player/mana_regen_sources", "value": worn}));
    value
}

fn run(value: Value) -> (Value, Value) {
    let prepared: PreparedV2 = serde_json::from_value(value).unwrap();
    assert_eq!(prepared_coverage(&prepared), Vec::<String>::new());
    let mut report = simulate_prepared(&prepared).unwrap();
    let plain = report.result.clone();
    assert!(report.add_rotation_stats());
    (plain, report.result)
}

/// What each regeneration source gained over every row, by item or spell id.
fn regen_gains(result: &Value) -> Vec<(Value, f64)> {
    let mut gains: Vec<(Value, f64)> = Vec::new();
    let rows = result.pointer(PLAYER).unwrap()["manaBreakdown"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for row in rows {
        if row["source"]["otherId"] != "OtherActionManaRegen" {
            continue;
        }
        for part in row["parts"].as_array().unwrap() {
            let gain = part["gain"].as_f64().unwrap();
            match gains.iter_mut().find(|(id, _)| *id == part["id"]) {
                Some(entry) => entry.1 += gain,
                None => gains.push((part["id"].clone(), gain)),
            }
        }
    }
    gains
}

fn gain(gains: &[(Value, f64)], id: Value) -> f64 {
    gains
        .iter()
        .find(|(found, _)| *found == id)
        .map_or(0.0, |(_, gain)| *gain)
}

#[test]
fn a_swap_that_changes_the_regeneration_sources_is_simulated() {
    let (plain, _) = run(with_sources(true, true));
    // The list is attribution only: the fight is the one with no list at all.
    let (without, _) = run(fixture());
    assert_eq!(
        plain.pointer(PLAYER).unwrap()["dps"],
        without.pointer(PLAYER).unwrap()["dps"]
    );
}

/// Each weapon's MP5 is credited only while its set is worn: the Pummeler set's weapon for the
/// opener, the own weapon for the rest of the fight, never both at once.
#[test]
fn each_sets_source_is_credited_while_that_set_is_worn() {
    let (_, both) = run(with_sources(true, true));
    let gains = regen_gains(&both);
    let wisdom = gain(&gains, json!({"spellId": 25918, "tag": -1}));
    let pull = gain(&gains, json!({"itemId": 11111}));
    let swapped = gain(&gains, json!({"itemId": 23455}));
    assert!(wisdom > 0.0 && pull > 0.0 && swapped > 0.0, "{gains:?}");
    // Per MP5, the two weapons share the fight Wisdom has all of, and the own weapon is worn
    // for most of it.
    let share = pull / 7.0 + swapped / 5.0;
    assert!((share - wisdom / 40.0).abs() < 1e-6 * wisdom, "{gains:?}");
    assert!(swapped / 5.0 > pull / 7.0, "{gains:?}");
}
