//! Forever's rules from public Forever combat logs of 6 and 7 December 2026 (client
//! 1.60.1.71309) on forever.warcraftlogs.com:
//!
//! - Execute's cast makes an attack of its own before the damage, and it rolls the party's
//!   Windfury Totem as the damage does. The hotfixes of 16 November 2026 had removed that roll;
//!   it is back since live hotfix push 114313 of 20 November. Counted on 101 warriors in 76
//!   reports, strikes with nothing else of the warrior within 150 ms: the totem's strike followed
//!   1,300 of 4,762 landed Executes, where each warrior's own Mortal Strikes and Bloodthirsts
//!   (1,398 of 10,531) predict 708 for one roll and 1,295 for two, and 44 of 353 avoided
//!   Executes, where one roll predicts 55.
//!
//! The Go reference keeps its own rules.

use forever_engine::{prepare_json_with, simulate_prepared, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

/// The live Fury reference's talents on the launch tree.
const FURY: &str = "30303213002-050530045120100231-2";
const EXECUTE: i64 = 20662;
const ITERATIONS: f64 = 400.0;
/// The tag of the attack action the totem's strike reports under.
const WINDFURY_TOTEM_STRIKE_TAG: i64 = 25584;

/// A Fury warrior under the party's Windfury Totem that casts nothing but Execute.
fn executioner(rules: Rules) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/mage/prepared-v2/production-warrior.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(ITERATIONS);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    request["raid"]["parties"][0]["buffs"]["windfuryTotem"] = json!(true);
    let player = &mut request["raid"]["parties"][0]["players"][0];
    if rules == Rules::Forever {
        player["talentsString"] = json!(FURY);
    }
    player["rotation"] = json!({"type": "TypeAPL", "prepullActions": [], "priorityList": [
        {"action": {"castSpell": {"spellId": {"spellId": EXECUTE}}}},
    ]});
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

fn effect<'a>(prepared: &'a Value, kind: &str) -> &'a Value {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == kind)
        .unwrap_or_else(|| panic!("no {kind} effect"))
}

/// Casts an iteration of every action a filter picks.
fn casts(prepared: &Value, picks: impl Fn(&Value) -> bool) -> f64 {
    let prepared = serde_json::from_value(prepared.clone()).unwrap();
    let report = simulate_prepared(&prepared).unwrap();
    let player = &report.result["raidMetrics"]["parties"][0]["players"][0];
    player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| picks(&action["id"]))
        .flat_map(|action| action["targets"].as_array().unwrap().iter())
        .map(|target| target["casts"].as_f64().unwrap_or(0.0))
        .sum::<f64>()
        / ITERATIONS
}

fn execute(id: &Value) -> bool {
    id["spellId"].as_i64() == Some(EXECUTE)
}

fn totem_strike(id: &Value) -> bool {
    id["tag"].as_i64() == Some(WINDFURY_TOTEM_STRIKE_TAG) && id["spellId"].as_i64().is_none()
}

/// Forever's rules turn the cast attack's roll on; the reference never has it.
#[test]
fn execute_rolls_the_totem_from_its_cast_attack() {
    let forever = executioner(Rules::Forever);
    assert_eq!(
        effect(&forever, "execute")["cast_attack_rolls_windfury_totem"],
        json!(true)
    );
    let reference = executioner(Rules::GoReference);
    assert!(effect(&reference, "execute")
        .get("cast_attack_rolls_windfury_totem")
        .is_none());
}

/// With the cast attack's roll, the totem strikes more often over the same Executes: the white
/// swings' share of the strikes stays, and Execute's share about doubles.
#[test]
fn the_cast_attack_adds_totem_strikes() {
    let forever = executioner(Rules::Forever);
    let mut before = forever.clone();
    before["effects"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|effect| effect["kind"] == "execute")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("cast_attack_rolls_windfury_totem");
    let executes = casts(&forever, execute);
    assert!(executes > 1.0, "{executes} Executes an iteration");
    let (now, then) = (
        casts(&forever, totem_strike),
        casts(&before, totem_strike),
    );
    assert!(now > then + 0.1 * executes, "{now} against {then}");
}
