//! `defenses` in a player's metrics (`sim --rotation-stats`): the health a tank pulls with and
//! the table the target's swing rolls on, at the pull and over the fight (MythicSim Discord
//! #feature-requests, 7 December 2026, WizardXeze).
//!
//! The values are the fight's own, so the checks here are against the fight: the pull's table
//! is one of the prepared rows the swings roll on, the fight's table predicts the outcomes the
//! same fight counted, and adding it changes nothing else in the result.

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

/// The result of a fixture with what `--rotation-stats` adds, and the result without it.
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

const STEPS: [&str; 7] = ["miss", "dodge", "parry", "block", "crit", "crush", "hit"];

/// The outcomes the target's swings at the player came to, in the table's order, and how many
/// swings there were.
fn counted(result: &Value) -> ([f64; 7], f64) {
    let swing = result["encounterMetrics"]["targets"][0]["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|action| action["targets"].as_array())
        .flatten()
        .find(|on| on["casts"].as_f64().is_some_and(|casts| casts > 0.0))
        .expect("the target swung at the player");
    let count = |key: &str| swing[key].as_f64().unwrap_or(0.0);
    (
        [
            count("misses"),
            count("dodges"),
            count("parries"),
            count("blocks"),
            count("crits"),
            count("crushes"),
            count("hits"),
        ],
        count("casts"),
    )
}

#[test]
fn a_tanks_defenses_are_the_fights_own() {
    for fixture in [WARRIOR, PALADIN, BEAR] {
        let prepared = prepared(fixture);
        let enemy = prepared.enemy.as_ref().expect("the target swings");
        let (result, plain) = results(&prepared);
        let defenses = &player(&result)["defenses"];
        assert_eq!(defenses["version"], 1, "{fixture}");
        assert_eq!(defenses["targetLevel"], 63, "{fixture}");
        assert!(number(&defenses["health"]) > 1000.0, "{fixture}");

        // The pull's table is a row the swings roll on, and its shares are one roll.
        let pull = &defenses["pull"];
        let near = |a: f64, b: f64| (a - b).abs() < 2e-6;
        let row = enemy
            .rolls
            .iter()
            .find(|rolls| {
                near(rolls.miss_chance, number(&pull["miss"]))
                    && near(rolls.dodge_chance, number(&pull["dodge"]))
                    && near(rolls.parry_chance, number(&pull["parry"]))
                    && near(rolls.block_chance, number(&pull["block"]))
                    && near(rolls.crit_chance, number(&pull["crit"]))
            })
            .unwrap_or_else(|| panic!("{fixture}: no prepared row is the pull's table {pull}"));
        assert!(
            near(row.crush_chance, number(&pull["crushChance"])),
            "{fixture}"
        );
        let before_crush = row.miss_chance
            + row.dodge_chance
            + row.parry_chance
            + row.block_chance
            + row.crit_chance;
        assert!(
            near(before_crush - 1.0, number(&pull["crushMargin"])),
            "{fixture}"
        );
        let total: f64 = STEPS.iter().map(|step| number(&pull[*step])).sum();
        assert!((total - 1.0).abs() < 1e-5, "{fixture}: {total}");

        // The fight's table is the mean of the swings' tables, so it predicts what the same
        // swings came to: each outcome's count is within five standard deviations of its share.
        let fight = &defenses["fight"];
        let (outcomes, swings) = counted(&result);
        assert_eq!(number(&defenses["swings"]), swings, "{fixture}");
        let total: f64 = STEPS.iter().map(|step| number(&fight[*step])).sum();
        assert!((total - 1.0).abs() < 1e-5, "{fixture}: {total}");
        for (step, count) in STEPS.iter().zip(outcomes) {
            let share = number(&fight[*step]);
            let deviation = (share * (1.0 - share) / swings).sqrt();
            assert!(
                (count / swings - share).abs() <= 5.0 * deviation + 1e-9,
                "{fixture} {step}: {count} of {swings} swings for a share of {share}"
            );
        }
        for share in ["critFree", "crushFree"] {
            let share = number(&fight[share]);
            assert!((0.0..=1.0).contains(&share), "{fixture}");
        }
        // A table with no crit on any swing took no crit, and the same for a crushing blow.
        if number(&fight["critFree"]) == 1.0 {
            assert_eq!(outcomes[4], 0.0, "{fixture}");
        }
        if number(&fight["crushFree"]) == 1.0 {
            assert_eq!(outcomes[5], 0.0, "{fixture}");
        }

        // Reading it changed nothing: the result is the plain one with the presentation keys
        // taken out again.
        let mut stripped = result.clone();
        let metrics = stripped["raidMetrics"]["parties"][0]["players"][0]
            .as_object_mut()
            .unwrap();
        for key in [
            "defenses",
            "healingNeeded",
            "effectiveRotation",
            "rotationStats",
            "rotationPresentationVersion",
            "extraAttackStrikes",
            "castCooldowns",
            "manaBreakdown",
            "procTriggers",
        ] {
            metrics.remove(key);
        }
        assert_eq!(stripped, plain, "{fixture}");
        assert!(player(&plain).get("defenses").is_none(), "{fixture}");
    }
}

/// The three tanks' pulls against sums done by hand from each request's gear, buffs, consumables
/// and talents (7 December 2026).
///
/// Health is the class's base, 20 for the first 20 Stamina and 15 a point above it (Forever's
/// 1 December 2026 hotfix), then what adds health outright:
///
/// - Protection Warrior (Undead): Stamina 111 base + 101 on gear + 4 chest enchant + 70 Prayer
///   of Fortitude (improved) + 16 Gift of the Wild (improved) + 15 Rumsey Rum Black Label = 317,
///   x 1.10 Blessing of Kings = 348. Health 1,689 + 20 + 328 x 15 + 1,200 Flask of the Titans =
///   7,829.
/// - Protection Paladin (Undead): Stamina 101 + 123 + 4 + 70 + 16 + 15 = 329, x 1.10 = 361.
///   Health 1,381 + 20 + 341 x 15 + 1,200 = 7,716.
/// - Feral Bear (Skyborne): Stamina 69 + 118 + 4 + 70 + 16 + 15 = 292, x 1.10 Kings x 1.20 Heart
///   of the Wild in Bear Form = 385. Health 1,483 + 20 + 365 x 15 + 1,200 + 1,240 Dire Bear Form
///   = 9,418.
///
/// The table against a level 63 target: its 15 points of skill over a level 60's defense take
/// 0.6% off miss, dodge, parry and block (5% each before it, and no base dodge) and add 0.6% to
/// its 5% crit; each point of defense over 300 gives 0.04% back on all five. A level 63 lands a
/// crushing blow on 15% of rolls.
///
/// - Warrior, 10 defense on gear (0.4%), Agility 281 at 20 a percent, Shield Specialization 5/5,
///   Insect Swarm on the target: miss 4.4 + 0.4 + 2 = 6.8, dodge 14.05 + 0.4 - 0.6 = 13.85, parry
///   4.4 + 0.4 = 4.8, block 4.4 + 0.4 + 5 = 9.8, crit 5.6 - 0.4 = 5.2. Shield Block is not up at
///   the pull.
/// - Paladin, 8 defense from Anticipation 2/5 (0.32%), Agility 216 at 19.7627 a percent with the
///   class's 0.7% base dodge, Deflection 5/5, Holy Shield cast before the pull: miss 4.72, dodge
///   0.7 + 10.9296 + 0.32 - 0.6 = 11.3496, parry 4.4 + 0.32 + 5 = 9.72, block 4.4 + 0.32 + 30 =
///   34.72, crit 5.28.
/// - Bear, no defense, Agility 383 at 20 a percent with the class's 0.9% base dodge, Feral
///   Swiftness 2/2: miss 4.4, dodge 0.9 + 19.15 + 4 - 0.6 = 23.45, no parry or block, crit 5.6.
///
/// The class and race base attributes, base health and Agility per dodge are the engine's own
/// tables, and the enchants' Stamina was read by simulating without them; the rest is summed
/// from the item and talent text.
const HAND_CHECKED: [(&str, f64, [f64; 6]); 3] = [
    (WARRIOR, 7829.0, [6.8, 13.85, 4.8, 9.8, 5.2, 15.0]),
    (PALADIN, 7716.0, [4.72, 11.3496, 9.72, 34.72, 5.28, 15.0]),
    (BEAR, 9418.0, [4.4, 23.45, 0.0, 0.0, 5.6, 15.0]),
];

#[test]
fn the_three_tanks_pull_as_the_hand_check_has_them() {
    for (fixture, health, want) in HAND_CHECKED {
        let (result, _) = results(&prepared(fixture));
        let defenses = &player(&result)["defenses"];
        assert_eq!(number(&defenses["health"]), health, "{fixture}");
        for (step, want) in STEPS.iter().zip(want) {
            let got = number(&defenses["pull"][*step]) * 100.0;
            assert!(
                (got - want).abs() < 5e-4,
                "{fixture} {step}: {got} for {want}"
            );
        }
    }
}

/// A fight in which nothing swings at the player has no `defenses`.
#[test]
fn a_fight_nothing_swings_in_has_none() {
    let prepared = prepared(MAGE);
    assert!(prepared.enemy.is_none());
    let (result, _) = results(&prepared);
    assert!(player(&result).get("defenses").is_none());
    assert!(player(&result).get("procTriggers").is_some());
}
