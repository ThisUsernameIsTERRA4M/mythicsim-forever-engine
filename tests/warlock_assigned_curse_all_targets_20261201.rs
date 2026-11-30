//! The Warlock's assigned curse on every target, under Forever's rules.
//!
//! `castWarlockAssignedCurse` with the target `AllTargets` builds no action in the reference
//! (Go's constructor returns nil for a set of units), so a cleave rotation asking for its curse
//! on every target cast nothing at all (a player's Demonology five target sim, 30 November
//! 2026). Under Forever's rules the action now puts the curse on the first target, in target
//! order, that lacks the Warlock's own curse or bane in that slot, one cast at a time. Every
//! other target keeps its single target meaning, `AllPlayers` is still dropped, and the Go
//! reference rules still build no action for `AllTargets`.

use forever_engine::{prepare_json_with, simulate_prepared, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

const WARLOCK: &str = "fixtures/mage/prepared-v2/production-affliction-warlock-wrack.request.json";

const CURSE_OF_THE_ELEMENTS: &str = "Aura gained: {SpellID: 1311680}";
const BANE_OF_AGONY: &str = "Aura gained: {SpellID: 11713}";
const BANE_OF_DOOM: &str = "Aura gained: {SpellID: 603}";
const SHADOW_BOLT: i64 = 25307;

fn request(targets: usize, curse: &str, rotation: Value) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(WARLOCK);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let target = request["encounter"]["targets"][0].clone();
    request["encounter"]["targets"] = Value::Array(vec![target; targets]);
    request["encounter"]["duration"] = json!(40);
    request["encounter"]["durationVariation"] = json!(0);
    let player = &mut request["raid"]["parties"][0]["players"][0];
    player["warlock"]["options"]["classOptions"]["curseOptions"] = json!(curse);
    player["rotation"] = rotation;
    request["simOptions"]["iterations"] = json!(1);
    request["simOptions"]["debugFirstIteration"] = json!(true);
    request["simOptions"]["randomSeed"] = json!("7");
    request
}

fn assigned_then_shadow_bolt(target: Value) -> Value {
    json!({
        "type": "TypeAPL",
        "priorityList": [
            {"action": {"castWarlockAssignedCurse": {"target": target}}},
            {"action": {"castSpell": {"spellId": {"spellId": SHADOW_BOLT}}}}
        ]
    })
}

fn log(request: &Value) -> String {
    log_under(request, Rules::Forever)
}

fn log_under(request: &Value, rules: Rules) -> String {
    let prepared = prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"));
    let prepared = serde_json::from_value(prepared).unwrap();
    let report = simulate_prepared(&prepared).unwrap();
    report.result["logs"].as_str().unwrap().to_string()
}

/// The targets, by their log name (`Target 1`), that gain the aura of a log line `gained`, in
/// order.
fn gained_on(log: &str, gained: &str) -> Vec<String> {
    log.lines()
        .filter(|line| line.contains(gained))
        .map(|line| {
            let start = line.find("[Target").expect("a target gains it") + 1;
            line[start..line[start..].find(']').unwrap() + start].to_string()
        })
        .collect()
}

#[test]
fn elements_on_all_targets_curses_every_target_once() {
    let log = log(&request(
        5,
        "Elements",
        assigned_then_shadow_bolt(json!({"type": "AllTargets"})),
    ));
    let targets = gained_on(&log, CURSE_OF_THE_ELEMENTS);
    // In target order, once each: the curse lasts the fight, so nothing is recast.
    let expected: Vec<String> = (1..=5).map(|n| format!("Target {n}")).collect();
    assert_eq!(targets, expected);
    // The rotation moves on once every target is cursed: five curse casts, then other casts.
    let casts: Vec<&str> = log
        .lines()
        .filter(|line| line.contains("] Casting {SpellID:"))
        .collect();
    let curses = casts
        .iter()
        .filter(|line| line.contains("{SpellID: 1311680}"))
        .count();
    assert_eq!(curses, 5);
    assert!(
        casts.len() > 10 && !casts.last().unwrap().contains("1311680"),
        "{casts:?}"
    );
}

#[test]
fn the_go_reference_still_builds_no_action_for_all_targets() {
    let request = request(
        5,
        "Elements",
        assigned_then_shadow_bolt(json!({"type": "AllTargets"})),
    );
    assert!(!log_under(&request, Rules::GoReference).contains(CURSE_OF_THE_ELEMENTS));
}

#[test]
fn current_target_still_curses_one_target() {
    let log = log(&request(
        5,
        "Elements",
        assigned_then_shadow_bolt(json!({"type": "CurrentTarget"})),
    ));
    assert_eq!(
        gained_on(&log, CURSE_OF_THE_ELEMENTS),
        vec!["Target 1".to_string()]
    );
}

#[test]
fn all_players_still_builds_no_action() {
    let log = log(&request(
        5,
        "Elements",
        assigned_then_shadow_bolt(json!({"type": "AllPlayers"})),
    ));
    assert!(!log.contains(CURSE_OF_THE_ELEMENTS));
}

#[test]
fn a_bane_on_all_targets_skips_a_target_holding_the_other_bane() {
    // Bane of Doom goes on the current target first; the assigned Agony then covers the rest
    // and never overwrites that Doom.
    let rotation = json!({
        "type": "TypeAPL",
        "priorityList": [
            {"action": {"castSpell": {"spellId": {"spellId": 603}}, "condition": {"not": {"val": {"dotIsActive": {"spellId": {"spellId": 603}}}}}}},
            {"action": {"castWarlockAssignedCurse": {"target": {"type": "AllTargets"}}}},
            {"action": {"castSpell": {"spellId": {"spellId": SHADOW_BOLT}}}}
        ]
    });
    let log = log(&request(3, "Agony", rotation));
    let doom = gained_on(&log, BANE_OF_DOOM);
    let agony = gained_on(&log, BANE_OF_AGONY);
    assert!(!doom.is_empty(), "Doom is cast");
    let doomed = &doom[0];
    assert!(
        !agony.iter().any(|target| target == doomed),
        "agony {agony:?} doom {doom:?}"
    );
    let mut covered = agony.clone();
    covered.sort();
    covered.dedup();
    assert_eq!(covered.len(), 2, "agony {agony:?}");
}
