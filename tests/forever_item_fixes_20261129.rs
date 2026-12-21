//! Three item fixes of 29 November 2026, under Forever's rules only:
//!
//! - Swine Fists (10760): "Equip: Spells and attacks against Swine deal 2 Nature damage."
//!   (Wowhead's Forever tooltip). The client has no Swine creature type, so the gloves register
//!   nothing. Before, the reference's proc dealt the damage on every hit against every target.
//! - Testament of Hope (13315), an off-hand book the pinned database lacks: a live client row
//!   (`data/forever-client-items.jsonl`) with 17 healing, 6 spell damage and 5 Spirit. Before,
//!   every sim wearing it was refused ("no item with id 13315").
//! - Thrash Blade (17705): "Chance on hit: Grants an extra attack on your next swing." A weapon
//!   proc at the assumed 1.08 a minute granting one main hand attack, as Flurry Axe's. Before, the
//!   blade did nothing.

#[path = "support/warrior_trees_20261104.rs"]
mod warrior_trees_20261104;

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const SWINE_FISTS: i64 = 10760;
const SWINE_FISTS_DAMAGE: i64 = 1293782;
const TESTAMENT_OF_HOPE: i64 = 13315;
const THRASH_BLADE: i64 = 17705;
/// The Fury Warrior's off hand (Bonescraper).
const OFF_HAND_DAGGER: i64 = 13368;
/// Legionnaire's Sword (19551): a one-hand sword of Thrash Blade's damage and speed, no effect.
const PLAIN_SWORD: i64 = 19551;

/// The Fury Warrior's gloves (Devilsaur Gauntlets) and main hand (Ironfoe).
const WARRIOR_GLOVES: i64 = 15063;
const IRONFOE: i64 = 11684;
/// The Shadow Priest's two-hand staff (Ironbark Staff), taken out to free the off hand.
const STAFF: i64 = 20220;

fn read(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

/// A fixture's request with the item `old` taken out and `new` (when not 0) worn in its place, and
/// few iterations. The equipment array holds items, not slots: preparation places each by type.
fn swapping(fixture: &str, old: i64, new: i64) -> Value {
    let mut request = read(&format!("fixtures/forever-gaps/{fixture}.request.json"));
    request["simOptions"]["iterations"] = json!(100);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    let equipment = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap();
    let before = equipment.len();
    equipment.retain(|item| item["id"].as_i64() != Some(old));
    assert_eq!(equipment.len(), before - 1, "{fixture} wears {old}");
    if new != 0 {
        equipment.push(json!({ "id": new }));
    }
    request
}

fn prepare(request: &Value, rules: Rules) -> Value {
    let mut request = request.clone();
    if rules == Rules::Forever {
        warrior_trees_20261104::forever_request(&mut request);
    }
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"))
}

fn has_spell(prepared: &Value, id: i64) -> bool {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .any(|spell| spell["action_id"]["spell_id"].as_i64() == Some(id))
}

fn effect<'a>(prepared: &'a Value, kind: &str, trigger_aura: &str) -> Option<&'a Value> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == kind && effect["trigger_aura"] == trigger_aura)
}

fn stat(prepared: &Value, name: &str) -> f64 {
    prepared["player"]["stats"][name].as_f64().unwrap_or(0.0)
}

/// The player's main hand white swings in a run through the gate, extra attacks included.
fn main_hand_swings(value: &Value) -> f64 {
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    result["raidMetrics"]["parties"][0]["players"][0]["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"] == json!({ "otherId": "OtherActionAttack", "tag": 1 }))
        .flat_map(|action| action["targets"].as_array().unwrap())
        .map(|target| target["casts"].as_f64().unwrap_or(0.0))
        .sum()
}

#[test]
fn swine_fists_register_nothing_under_forevers_rules() {
    let request = swapping("dps-warrior-pummel", WARRIOR_GLOVES, SWINE_FISTS);
    let forever = prepare(&request, Rules::Forever);
    assert!(!has_spell(&forever, SWINE_FISTS_DAMAGE));
    assert!(forever["effects"]
        .as_array()
        .unwrap()
        .iter()
        .all(|effect| effect["trigger_aura"]
            .as_str()
            .is_none_or(|aura| !aura.contains("Swine"))));
}

#[test]
fn the_reference_keeps_swine_fists_proc() {
    let request = swapping("dps-warrior-pummel", WARRIOR_GLOVES, SWINE_FISTS);
    let reference = prepare(&request, Rules::GoReference);
    assert!(has_spell(&reference, SWINE_FISTS_DAMAGE));
}

#[test]
fn testament_of_hope_is_worn_with_its_live_stats() {
    let without = prepare(
        &swapping("shadow-priest-chastise", STAFF, 0),
        Rules::Forever,
    );
    let with = prepare(
        &swapping("shadow-priest-chastise", STAFF, TESTAMENT_OF_HOPE),
        Rules::Forever,
    );
    // The book's 6 spell damage, which the priest's sheet raises a little; healing goes up too.
    let spell_damage = stat(&with, "SpellDamage") - stat(&without, "SpellDamage");
    assert!((6.0..7.0).contains(&spell_damage), "{spell_damage}");
    assert!(stat(&with, "HealingPower") > stat(&without, "HealingPower"));
}

#[test]
fn thrash_blade_grants_extra_attacks_under_forevers_rules() {
    let request = swapping("dps-warrior-pummel", IRONFOE, THRASH_BLADE);
    let forever = prepare(&request, Rules::Forever);
    let thrash = effect(&forever, "extra_attack_proc", "Thrash Blade Proc").expect("Thrash");
    assert_eq!(thrash["attacks"], 1);
    assert!(!thrash["chances"].as_array().unwrap().is_empty());
    // Alone in the main hand (the off hand dagger taken out), the extra attacks are main hand
    // swings beyond the ones a plain sword of the same speed gets.
    let alone = |weapon| {
        let mut request = swapping("dps-warrior-pummel", IRONFOE, weapon);
        request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
            .as_array_mut()
            .unwrap()
            .retain(|item| item["id"].as_i64() != Some(OFF_HAND_DAGGER));
        prepare(&request, Rules::Forever)
    };
    let forever = alone(THRASH_BLADE);
    let plain = alone(PLAIN_SWORD);
    let with = main_hand_swings(&forever);
    let without = main_hand_swings(&plain);
    assert!(with > 1.01 * without, "{with} against {without}");
}

#[test]
fn the_reference_leaves_thrash_blade_unregistered() {
    let request = swapping("dps-warrior-pummel", IRONFOE, THRASH_BLADE);
    let reference = prepare(&request, Rules::GoReference);
    assert!(effect(&reference, "extra_attack_proc", "Thrash Blade Proc").is_none());
}
