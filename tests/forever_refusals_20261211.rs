//! Forever raid gear that refused real players' sims between 10 and 11 December 2026 with "no
//! item with id N". Each row is the item's Wowhead Forever tooltip, read by
//! `tools/rust_client_items.py add`, checked against the client's Item row (1.60.1.71346):
//!
//! - Vaelorian's Clutches (278264), three Assassination Rogue Quick Sims: leather hands, 123
//!   armor, +17 Agility, +16 Stamina, +10 Fire Resistance, 33 attack power against Demons and 2%
//!   hit with off hand attacks (Increased Off Hand Hit 02, 1306681: a hit chance aura of 2).
//! - Key to the Kingdom (228166), an Arcane Mage: a staff with 94 spell damage and healing and 5
//!   spell penetration. Its lock picking use is left out.
//! - Stillwater Striders (278930), a Subtlety Rogue's Best Gear: leather feet with 1% crit. The
//!   doubling "while in or on Water" is left out: a fight here states no water.
//! - Robe of Withered Boughs (278236), five Shadow Priest sims: 30 spell damage and healing. Its
//!   root and snare resistance is left out.
//! - Boots of Hidden Tracks (278503), two Combat Rogue Best Gear sims: plain stats. Its stealth
//!   line is left out.
//! - Featherstorm Longbow (278219), two Survival Hunter sims: a bow of 74 to 139 damage at 2.90
//!   (81 to 152 in the row since). Its Storm Shot chance on hit states no
//!   chance, and its spell (1306765) has no SpellAuraOptions row, so no row states a rate. Since
//!   22 December 2026 it procs at the rate public logs measured, 1.95 a minute
//!   (`tests/forever_featherstorm_longbow_20261222.rs`).

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const ROGUE: &str = "fixtures/forever-gaps/assassination-rogue-vaelorians-clutches.request.json";
const HUNTER: &str = "fixtures/forever-gaps/survival-hunter-featherstorm-longbow.request.json";
const MAGE: &str = "fixtures/forever-gaps/arcane-mage-key-to-the-kingdom.request.json";
const SUBTLETY: &str = "fixtures/forever-gaps/subtlety-rogue-stillwater-striders.request.json";
const PRIEST: &str = "fixtures/forever-gaps/shadow-priest-robe-of-withered-boughs.request.json";
const COMBAT: &str = "fixtures/forever-gaps/combat-rogue-boots-of-hidden-tracks.request.json";

const VAELORIANS_CLUTCHES: i64 = 278264;
const FEATHERSTORM_LONGBOW: i64 = 278219;
const KEY_TO_THE_KINGDOM: i64 = 228166;
const STILLWATER_STRIDERS: i64 = 278930;
const ROBE_OF_WITHERED_BOUGHS: i64 = 278236;
const STORM_SHOT: &str = "1306765";

fn request(fixture: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(20);
    request
}

/// A fixture's request with the slot that holds `id` emptied.
fn without(fixture: &str, id: i64) -> Value {
    let mut request = request(fixture);
    let slot = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|item| item["id"] == id)
        .unwrap_or_else(|| panic!("{fixture} wears no {id}"));
    *slot = json!({});
    request
}

fn against(mut request: Value, mob_type: &str) -> Value {
    for target in request["encounter"]["targets"].as_array_mut().unwrap() {
        target["mobType"] = json!(mob_type);
    }
    request
}

fn prepared(request: &Value) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err}"))
}

fn simulate(value: &Value) -> Value {
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    let player = result["raidMetrics"]["parties"][0]["players"][0].clone();
    let done = |metric: &str| player[metric]["avg"].as_f64().unwrap_or(0.0);
    assert!(done("dps") > 0.0 || done("hps") > 0.0);
    player
}

fn stat(prepared: &Value, name: &str) -> f64 {
    prepared["player"]["stats"][name].as_f64().unwrap_or(0.0)
}

fn added(with: &Value, without: &Value, name: &str) -> f64 {
    stat(with, name) - stat(without, name)
}

/// The prepared spells' hit bonus, by the hand their proc mask names.
fn hit_bonuses(prepared: &Value, mask: &str) -> Vec<f64> {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|spell| {
            spell["proc_mask"]
                .as_array()
                .is_some_and(|masks| masks.iter().any(|m| m.as_str() == Some(mask)))
        })
        .map(|spell| spell["bonus_hit_percent"].as_f64().unwrap())
        .collect()
}

fn mob_type_bonus<'a>(prepared: &'a Value, aura: &str) -> Option<&'a Value> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "mob_type_bonus" && effect["aura"] == aura)
}

#[test]
fn every_refused_character_now_prepares_and_runs() {
    for fixture in [ROGUE, HUNTER, MAGE, SUBTLETY, PRIEST, COMBAT] {
        simulate(&prepared(&request(fixture)));
    }
}

/// The clutches add 2% hit to the off hand's white swings and special attacks and nothing to the
/// main hand's.
#[test]
fn vaelorians_clutches_add_off_hand_hit_alone() {
    let with = prepared(&request(ROGUE));
    let bare = prepared(&without(ROGUE, VAELORIANS_CLUTCHES));
    for mask in ["ProcMaskMeleeOHAuto", "ProcMaskMeleeOHSpecial"] {
        let (with, bare) = (hit_bonuses(&with, mask), hit_bonuses(&bare, mask));
        assert!(!with.is_empty(), "{mask}");
        for (with, bare) in with.iter().zip(&bare) {
            assert_eq!(with - bare, 2.0, "{mask}");
        }
    }
    for mask in ["ProcMaskMeleeMHAuto", "ProcMaskMeleeMHSpecial"] {
        assert_eq!(hit_bonuses(&with, mask), hit_bonuses(&bare, mask), "{mask}");
    }
    assert_eq!(added(&with, &bare, "MeleeHitRating"), 0.0);
    assert_eq!(added(&with, &bare, "FireResistance"), 10.0);
}

/// Against Demons the clutches add 33 attack power, melee and ranged; against no type, nothing.
#[test]
fn vaelorians_clutches_add_attack_power_against_demons_alone() {
    let demons = prepared(&against(request(ROGUE), "MobTypeDemon"));
    let effect = mob_type_bonus(&demons, "Vaelorian's Clutches").expect("the Demon bonus");
    assert_eq!(effect["attack_power"], 33.0);
    assert_eq!(effect["ranged_attack_power"], 33.0);
    simulate(&demons);
    let undead = prepared(&against(request(ROGUE), "MobTypeUndead"));
    assert!(mob_type_bonus(&undead, "Vaelorian's Clutches").is_none());
}

/// The bow prepares its Storm Shot and the same character without the bow prepares none. This
/// Survival Hunter fights in melee, so the rate and the damage are checked on a hunter who shoots
/// (`tests/forever_featherstorm_longbow_20261222.rs`).
#[test]
fn featherstorm_longbow_prepares_storm_shot() {
    let with = prepared(&request(HUNTER));
    assert!(with.to_string().contains(STORM_SHOT));
    simulate(&with);
    let bare = prepared(&without(HUNTER, FEATHERSTORM_LONGBOW));
    assert!(!bare.to_string().contains(STORM_SHOT));
    assert!(!simulate(&bare).to_string().contains(STORM_SHOT));
    assert!(stat(&with, "RangedAttackPower") >= stat(&bare, "RangedAttackPower"));
}

#[test]
fn key_to_the_kingdom_gives_spell_damage_and_penetration() {
    let with = prepared(&request(MAGE));
    let bare = prepared(&without(MAGE, KEY_TO_THE_KINGDOM));
    // 98 at item level 70 since the item pass of 14 December 2026 (94 at 65).
    assert_eq!(added(&with, &bare, "SpellDamage"), 98.0);
    assert_eq!(added(&with, &bare, "HealingPower"), 98.0);
    assert_eq!(added(&with, &bare, "SpellPiercing"), 5.0);
}

/// 1% crit at its base value: 14 crit rating, never the doubled 28.
#[test]
fn stillwater_striders_give_their_base_crit_alone() {
    let with = prepared(&request(SUBTLETY));
    let bare = prepared(&without(SUBTLETY, STILLWATER_STRIDERS));
    assert_eq!(added(&with, &bare, "MeleeCritRating"), 14.0);
}

/// The robe's 30 damage and healing, beside the spell power this Priest draws from its 12 Intellect
/// (13 after Blessing of Kings; 17 Intellect until the item pass of 14 December 2026 traded 5 of
/// it and 9 Stamina for 2% hit), the same for both.
#[test]
fn robe_of_withered_boughs_gives_thirty_spell_damage_and_healing() {
    let with = prepared(&request(PRIEST));
    let bare = prepared(&without(PRIEST, ROBE_OF_WITHERED_BOUGHS));
    let intellect = added(&with, &bare, "Intellect");
    assert_eq!(intellect, 13.0);
    let damage = added(&with, &bare, "SpellDamage");
    assert_eq!(damage, added(&with, &bare, "HealingPower"));
    assert!(
        (30.0..=30.0 + intellect / 2.0).contains(&damage),
        "{damage}"
    );
}
