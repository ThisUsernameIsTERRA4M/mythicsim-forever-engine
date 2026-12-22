//! Enchant values Blizzard's WoW Forever hotfixes changed on the server, under Forever's rules
//! only (the Go reference keeps its own). The client rows still carry the old values;
//! docs/mechanics.md has the evidence.
//!
//! - 8 December 2026, Items and Spells: "Lesser Arcanum of Constitution Health increased by 50%."
//!   SpellItemEnchantment 1503, 100 Health to 150.
//! - 9 December 2026, Professions, Enchanting: "Enchant Bracer - Lesser Deflection and Enchant
//!   Necklace - Deflection now grant their stated +5 Defense (was incorrectly +2)." Both are
//!   SpellItemEnchantment 925.
//! - 22 December 2026, live rows (push 115234): Arcanum of Rapidity, SpellItemEnchantment 2543,
//!   grants 1% casting speed beside its 1% melee and ranged attack speed.

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

/// An Undead tank under Forever's rules, and a request the reference prepares (the warrior
/// wears Forever client items the reference lacks).
const PROTECTION_WARRIOR: &str = "fixtures/level-gap/protection-warrior.request.json";
const HOLY_PALADIN: &str = "fixtures/mage/prepared-v2/holy-paladin-healing.request.json";
const DEFLECTION: i64 = 925;
const LESSER_ARCANUM_OF_CONSTITUTION: i64 = 1503;
const ARCANUM_OF_RAPIDITY: i64 = 2543;
const CAST_SPEED: [&str; 3] = ["player", "pseudo_stats", "cast_speed_multiplier"];
const MELEE_SPEED: [&str; 3] = ["melee", "melee_speed_multiplier", ""];
const HEAD: usize = 0;
const NECK: usize = 1;
const WRIST: usize = 5;

/// The rules' fixture with the slot's enchant set to `enchant` (0 for none).
fn with_enchant(slot: usize, enchant: i64, rules: Rules) -> Vec<u8> {
    let fixture = match rules {
        Rules::Forever => PROTECTION_WARRIOR,
        Rules::GoReference => HOLY_PALADIN,
    };
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(20);
    request["raid"]["parties"][0]["players"][0]["equipment"]["items"][slot]["enchant"] =
        json!(enchant);
    serde_json::to_vec(&request).unwrap()
}

fn stat(slot: usize, enchant: i64, rules: Rules, name: &str) -> f64 {
    let prepared = prepare_json_with(&with_enchant(slot, enchant, rules), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"));
    prepared["player"]["stats"][name].as_f64().unwrap()
}

/// What the enchant adds to the stat over the slot without an enchant.
fn added(slot: usize, enchant: i64, rules: Rules, name: &str) -> f64 {
    stat(slot, enchant, rules, name) - stat(slot, 0, rules, name)
}

#[test]
fn deflection_on_the_neck_grants_five_defense_under_forevers_rules() {
    assert_eq!(
        added(NECK, DEFLECTION, Rules::Forever, "DefenseRating"),
        5.0
    );
}

#[test]
fn lesser_deflection_on_the_bracer_grants_five_defense_under_forevers_rules() {
    assert_eq!(
        added(WRIST, DEFLECTION, Rules::Forever, "DefenseRating"),
        5.0
    );
}

/// The reference row (and the client's SpellEffect) is +2, which the reference keeps.
#[test]
fn the_reference_keeps_two_defense_for_deflection() {
    assert_eq!(
        added(NECK, DEFLECTION, Rules::GoReference, "DefenseRating"),
        2.0
    );
    assert_eq!(
        added(WRIST, DEFLECTION, Rules::GoReference, "DefenseRating"),
        2.0
    );
}

#[test]
fn lesser_arcanum_of_constitution_grants_150_health_under_forevers_rules() {
    assert_eq!(
        added(
            HEAD,
            LESSER_ARCANUM_OF_CONSTITUTION,
            Rules::Forever,
            "Health"
        ),
        150.0
    );
}

/// The reference row (and the client's SpellEffect) is 100, which the reference keeps.
#[test]
fn the_reference_keeps_100_health_for_lesser_arcanum_of_constitution() {
    assert_eq!(
        added(
            HEAD,
            LESSER_ARCANUM_OF_CONSTITUTION,
            Rules::GoReference,
            "Health"
        ),
        100.0
    );
}

/// What the enchant multiplies the prepared unit's speed by over the slot without an enchant.
fn speed_ratio(enchant: i64, rules: Rules, path: [&str; 3]) -> f64 {
    let read = |enchant: i64| {
        let prepared = prepare_json_with(&with_enchant(HEAD, enchant, rules), "rust", rules)
            .unwrap_or_else(|err| panic!("{err}"));
        let value = match path[2] {
            "" => &prepared[path[0]][path[1]],
            key => &prepared[path[0]][path[1]][key],
        };
        value.as_f64().unwrap()
    };
    read(enchant) / read(0)
}

/// The live row of 22 December 2026: aura 342 (melee and ranged) and aura 65 (casting), 1% each.
#[test]
fn arcanum_of_rapidity_hastens_casts_and_attacks_under_forevers_rules() {
    for path in [CAST_SPEED, MELEE_SPEED] {
        let ratio = speed_ratio(ARCANUM_OF_RAPIDITY, Rules::Forever, path);
        assert!((ratio - 1.01).abs() < 1e-9, "{path:?}: {ratio}");
    }
}

/// The reference row grants melee and ranged attack speed alone.
#[test]
fn the_reference_keeps_arcanum_of_rapidity_off_casting_speed() {
    let ratio = speed_ratio(ARCANUM_OF_RAPIDITY, Rules::GoReference, CAST_SPEED);
    assert_eq!(ratio, 1.0);
}
