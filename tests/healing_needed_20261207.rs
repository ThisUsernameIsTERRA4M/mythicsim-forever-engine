//! `healingNeeded` in a player's metrics (`sim --rotation-stats`): the least steady healing per
//! second from others each fight could be lived through on (MythicSim Discord
//! #feature-requests, 7 December 2026, WizardXeze).
//!
//! The checks are against the fight's own accounts: the health lost per second is the damage
//! the result already reports, the self healing is what the health resources gained, the need
//! sits between the two bounds any answer must respect, and adding it changes nothing else.

use forever_engine::{
    contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::Value;
use std::{fs, path::Path};

const WARRIOR: &str = "fixtures/level-gap/protection-warrior.request.json";
const PALADIN: &str = "fixtures/class-tuning-20261204/protection-paladin.request.json";
const BEAR: &str = "fixtures/class-tuning-20261204/feral-bear-druid.request.json";
const MAGE: &str = "fixtures/level-gap/frost-mage.request.json";

fn prepared(fixture: &str) -> PreparedV2 {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    let value: Value = prepare_json_with(&fs::read(path).unwrap(), "rust", Rules::Forever).unwrap();
    serde_json::from_value(value).unwrap()
}

fn results(prepared: &PreparedV2) -> (Value, Value) {
    let mut report = simulate_prepared(prepared).unwrap();
    let plain = report.result.clone();
    assert!(report.add_rotation_stats());
    (report.result, plain)
}

fn player(result: &Value) -> &Value {
    &result["raidMetrics"]["parties"][0]["players"][0]
}

fn number(value: &Value) -> f64 {
    value
        .as_f64()
        .unwrap_or_else(|| panic!("{value} is no number"))
}

#[test]
fn a_tanks_healing_needed_fits_the_fights_own_accounts() {
    for fixture in [WARRIOR, PALADIN, BEAR] {
        let (result, plain) = results(&prepared(fixture));
        let metrics = player(&result);
        let needed = &metrics["healingNeeded"];
        let fights = number(&result["iterationsDone"]);
        assert_eq!(needed["version"], 1, "{fixture}");
        assert_eq!(number(&needed["fights"]), fights, "{fixture}");

        // The health lost a second is at least the damage taken the result reports (the
        // target's swings), and more only by what the player spends itself.
        let lost = number(&needed["damageTaken"]);
        let dtps = number(&metrics["dtps"]["avg"]);
        assert!(
            lost >= dtps - 0.01,
            "{fixture}: {lost} lost for {dtps} taken"
        );
        assert!(lost < dtps * 1.1, "{fixture}: {lost} lost for {dtps} taken");

        // The need is ranked, and never less than the fight's whole account allows: what was
        // lost, less the self healing as cast, less the bar spent once over the fight. It can
        // be more than the health lost a second: a hard stretch outruns the bar (the Bear).
        let median = number(&needed["median"]);
        let p95 = number(&needed["p95"]);
        let max = number(&needed["max"]);
        assert!(median <= p95 && p95 <= max, "{fixture}");
        assert_eq!(needed["unsurvivable"], 0, "{fixture}");
        let self_healing = number(&needed["selfHealing"]);
        let health = number(&metrics["defenses"]["health"]);
        let seconds = number(&result["avgIterationDuration"]);
        // Last Stand lends up to 30% of the bar once more, and a fight can be 15 s shorter.
        let floor = lost - self_healing - 1.3 * health / (seconds - 15.0);
        assert!(
            median > floor && median < 2.0 * lost,
            "{fixture}: median {median} outside {floor} to twice {lost}"
        );

        // Reading it changed nothing.
        let mut stripped = result.clone();
        let object = stripped["raidMetrics"]["parties"][0]["players"][0]
            .as_object_mut()
            .unwrap();
        for key in [
            "healingNeeded",
            "defenses",
            "effectiveRotation",
            "rotationStats",
            "rotationPresentationVersion",
            "extraAttackStrikes",
            "castCooldowns",
            "manaBreakdown",
            "procTriggers",
        ] {
            object.remove(key);
        }
        assert_eq!(stripped, plain, "{fixture}");
        assert!(player(&plain).get("healingNeeded").is_none(), "{fixture}");
    }
}

/// Each tank's first fight, checked apart from the engine (7 December 2026): the fight's log
/// lists every "Spent" and "Gained" health line with its time, and a separate script found the
/// least steady healing on those lines two ways, replaying them with a search and taking the
/// largest (net loss in a window - health at its start) / its length over every window. Both
/// gave these to the third decimal:
///
/// - Protection Warrior, 109.6 s, pulls at 7,491 of 7,829 after Bloodrage: 40 losses of 661.839
///   a second, 11 self heals of 26.062 a second, needs 581.985. Spending the bar once over the
///   whole fight would ask for 567.4, so a stretch inside the fight is what sets it.
/// - Protection Paladin, 109.6 s, pulls full at 7,716: 786.450 lost, 21.124 healed, needs
///   757.482 (694.9 over the whole fight). 758.920 lost since the fixture's Elixir of Cunning
///   adds no Intellect beside Arcane Brilliance (12 December 2026): the log's own "Spent" lines
///   give 758.94 a second over its 109.58 s, the need and the self healing are unchanged.
///   782.438 lost, 21.124 healed, needs 746.592 since seal hits roll weapon procs (21 December
///   2026): the extra rolls change the fight's draws. Recounted both ways from the log printed
///   with exact times; its two-decimal times put the 36.64 s stretch from 0.39 s at 746.456.
/// - Feral Bear, 126.6 s, pulls at 7,218 of 9,418 (the form's health is not filled before the
///   pull): 871.874 lost, 2.520 healed, needs 878.215, more than it loses on average, because
///   its worst stretch outruns the bar.
#[test]
fn each_tanks_first_fight_needs_what_the_separate_check_found() {
    for (fixture, lost, self_healing, need) in FIRST_FIGHTS {
        let mut value = serde_json::to_value(prepared(fixture)).unwrap();
        value["sim"]["iterations"] = serde_json::json!(1);
        value["sim"]["debug_first_iteration"] = serde_json::json!(true);
        let one: PreparedV2 = serde_json::from_value(value).unwrap();
        let (result, _) = results(&one);
        let needed = &player(&result)["healingNeeded"];
        assert_eq!(needed["fights"], 1, "{fixture}");
        for (key, want) in [
            ("damageTaken", lost),
            ("selfHealing", self_healing),
            ("median", need),
            ("p95", need),
            ("max", need),
        ] {
            let got = number(&needed[key]);
            assert!(
                (got - want).abs() < 0.002,
                "{fixture} {key}: {got} for {want}"
            );
        }
    }
}

// fixture, health lost a second, self healing a second, healing needed a second.
const FIRST_FIGHTS: [(&str, f64, f64, f64); 3] = [
    (WARRIOR, 661.839, 26.062, 581.985),
    (PALADIN, 782.438, 21.124, 746.592),
    (BEAR, 871.874, 2.520, 878.215),
];

/// Several targets swing at the tank at once, so losses land moments apart and can take the
/// bar within one of them. The search for each fight ends, every fight is counted, and a fight
/// that needs the bar refilled within a moment is one no stream saves, not a figure in the
/// millions.
///
/// The second fixture is the one the search once never came back from (five targets on a
/// Paladin with 5,821 health under the reference's rules, which the golden suite runs): it
/// kept doubling its guess until the numbers were too large to narrow.
#[test]
fn a_tank_of_several_targets_gets_an_answer() {
    for (fixture, rules) in [
        (
            "fixtures/forever-gaps/enhancement-shaman-tank-four-targets.request.json",
            Rules::Forever,
        ),
        (
            "fixtures/forever-gaps/ret-protection-paladin-change-target-casts-go-tree.request.json",
            Rules::GoReference,
        ),
    ] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
        let value: Value = prepare_json_with(&fs::read(path).unwrap(), "rust", rules).unwrap();
        let prepared: PreparedV2 = serde_json::from_value(value).unwrap();
        let (result, _) = results(&prepared);
        let metrics = player(&result);
        let needed = &metrics["healingNeeded"];
        let fights = number(&result["iterationsDone"]);
        assert_eq!(number(&needed["fights"]), fights, "{fixture}");
        assert!(number(&needed["unsurvivable"]) <= fights, "{fixture}");
        let health = number(&metrics["defenses"]["health"]);
        for rank in ["median", "p95", "max"] {
            if let Some(rate) = needed.get(rank).and_then(Value::as_f64) {
                assert!(
                    (0.0..=10.0 * health).contains(&rate),
                    "{fixture} {rank}: {rate} on a bar of {health}"
                );
            }
        }
    }
    // The Paladin's five targets take a full bar within a moment in 19 of its 50 fights.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "fixtures/forever-gaps/ret-protection-paladin-change-target-casts-go-tree.request.json",
    );
    let value: Value =
        prepare_json_with(&fs::read(path).unwrap(), "rust", Rules::GoReference).unwrap();
    let (result, _) = results(&serde_json::from_value(value).unwrap());
    let needed = &player(&result)["healingNeeded"];
    assert_eq!(needed["unsurvivable"], 19);
    assert!(needed.get("p95").is_none() && needed.get("max").is_none());
}

/// A caster nothing swings at, who spends no health, has no `healingNeeded`.
#[test]
fn a_player_who_loses_no_health_has_none() {
    let (result, _) = results(&prepared(MAGE));
    assert!(player(&result).get("healingNeeded").is_none());
}
