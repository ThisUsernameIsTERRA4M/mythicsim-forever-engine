//! Forever raid gear that refused real players' sims on 11 and 12 December 2026 with "no item
//! with id N". Each row is the item's Wowhead Forever tooltip, read by
//! `tools/rust_client_items.py add`, checked against the client's Item row (1.60.1.71346):
//!
//! - Sorrow's Reflection (278667), five Affliction Warlock Quick Sims: a Nature wand of 96 to 180
//!   at 1.80, 0.5% crit (7 crit rating), 22 healing and 7 damage.
//! - Rumination (278218), seven DPS and Protection Warrior sims: a sword of 82 to 154 at 2.50 and
//!   20 attack power. Its "Misses with Rumination have a 50% chance to strike again" is a dummy
//!   aura (1306682) that names no spell, so the sword is worn without it.
//! - Mask of Festering Madness (278237), three Combat Rogue Quick Sims: leather head with 1.2% hit
//!   (12 hit rating). Its shorter diseases on the wearer are left out.
//! - Prism of Duality (278304), an Enhancement Shaman's Best Gear: a trinket with 1.2% hit. Its
//!   Nature or Arcane damage on harmful spells is a dummy aura (1308128) that names no spell, so
//!   the trinket is worn without it. The same character wears Totem of Elders (278963), whose
//!   Flame Shock extension is a dummy aura too (1308939) and is left out.
//! - Soulrip Staff (278229), an Affliction Warlock: a staff with 94 spell damage and healing whose
//!   equip aura (1307315, ProcChance 100, 1 sec recovery) casts Soulrip (1307288), 82 to 114
//!   Shadow on the target, on each harmful spell the wearer casts, three times as much against
//!   Undead, as Farraki Kris's Blood Sacrifice is read.
//! - Wand of Forgotten Wails (278226), two Shadow Priests: 13 spell damage and healing.
//! - Greathelm of the Colossus (278258), a DPS Warrior: plate head with 230 bonus armor and 1% hit.
//!   Its longer melee reach is left out.
//! - Gharalis' Nightmare (278504), a Retribution Paladin: 42 attack power and 23 spell damage
//!   against Undead. Its charm resistance is left out.
//! - Bulwark of Lost Seasons (278216), refused before: a shield with 12 Defense. Its damage on a
//!   block is a dummy aura (1306676) whose season no row states, and is left out.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const AFFLICTION: &str = "fixtures/forever-gaps/affliction-warlock-sorrows-reflection.request.json";
const WARRIOR: &str = "fixtures/forever-gaps/dps-warrior-rumination.request.json";
const ROGUE: &str = "fixtures/forever-gaps/combat-rogue-mask-of-festering-madness.request.json";
const SHAMAN: &str = "fixtures/forever-gaps/enhancement-shaman-prism-of-duality.request.json";
const SOULRIP: &str = "fixtures/forever-gaps/affliction-warlock-soulrip-staff.request.json";
const PRIEST: &str = "fixtures/forever-gaps/shadow-priest-wand-of-forgotten-wails.request.json";
const GREATHELM: &str = "fixtures/forever-gaps/dps-warrior-greathelm-of-the-colossus.request.json";
const PALADIN: &str = "fixtures/forever-gaps/retribution-paladin-gharalis-nightmare.request.json";

const SORROWS_REFLECTION: i64 = 278667;
const RUMINATION: i64 = 278218;
const MASK_OF_FESTERING_MADNESS: i64 = 278237;
const PRISM_OF_DUALITY: i64 = 278304;
const TOTEM_OF_ELDERS: i64 = 278963;
const SOULRIP_STAFF: i64 = 278229;
const WAND_OF_FORGOTTEN_WAILS: i64 = 278226;
const GREATHELM_OF_THE_COLOSSUS: i64 = 278258;
const BULWARK_OF_LOST_SEASONS: i64 = 278216;

/// The spells of the dummy auras left out: Rumination's two strikes, Prism of Duality's aura and
/// its two hits, Totem of Elders' aura and Bulwark of Lost Seasons' aura and four hits.
const LEFT_OUT_SPELLS: [i64; 12] = [
    1306682, 1306683, 1306684, 1308128, 1308131, 1308132, 1308939, 1306675, 1306676, 1306677,
    1306678, 1306679,
];
const SOULRIP_HIT: i64 = 1307288;

fn request(fixture: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(20);
    request
}

fn items(request: &mut Value) -> &mut Vec<Value> {
    request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap()
}

/// A fixture's request with the slot that holds `id` emptied.
fn without(fixture: &str, id: i64) -> Value {
    let mut request = request(fixture);
    let slot = items(&mut request)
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

fn mob_type_bonus<'a>(prepared: &'a Value, aura: &str) -> Option<&'a Value> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "mob_type_bonus" && effect["aura"] == aura)
}

/// Whether a prepared character or a result names this spell id anywhere.
fn names_spell(value: &Value, spell: i64) -> bool {
    value.to_string().contains(&spell.to_string())
}

/// The damage a result's player dealt with this spell, over every iteration.
fn spell_damage(player: &Value, spell: i64) -> f64 {
    player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"]["spellId"] == spell)
        .flat_map(|action| action["targets"].as_array().unwrap())
        .map(|target| target["damage"].as_f64().unwrap_or(0.0))
        .sum()
}

#[test]
fn every_refused_character_now_prepares_and_runs() {
    for fixture in [
        AFFLICTION, WARRIOR, ROGUE, SHAMAN, SOULRIP, PRIEST, GREATHELM, PALADIN,
    ] {
        simulate(&prepared(&request(fixture)));
    }
}

#[test]
fn sorrows_reflection_gives_crit_healing_and_damage() {
    let with = prepared(&request(AFFLICTION));
    let bare = prepared(&without(AFFLICTION, SORROWS_REFLECTION));
    assert_eq!(added(&with, &bare, "MeleeCritRating"), 7.0);
    // 24 and 8 at item level 70 since the item pass of 14 December 2026 (22 and 7 at 65).
    assert_eq!(added(&with, &bare, "HealingPower"), 24.0);
    assert_eq!(added(&with, &bare, "SpellDamage"), 8.0);
}

/// Rumination is a plain sword with 24 attack power (20 until the item pass of 14 December
/// 2026): no strike again is prepared or dealt.
#[test]
fn rumination_is_worn_without_its_strike_again() {
    let with = prepared(&request(WARRIOR));
    let bare = prepared(&without(WARRIOR, RUMINATION));
    assert!(added(&with, &bare, "AttackPower") >= 24.0);
    assert_eq!(added(&with, &bare, "RangedAttackPower"), 24.0);
    let player = simulate(&with);
    for spell in LEFT_OUT_SPELLS {
        assert!(!names_spell(&with, spell), "{spell}");
        assert!(!names_spell(&player, spell), "{spell}");
    }
}

#[test]
fn mask_of_festering_madness_gives_its_hit() {
    let with = prepared(&request(ROGUE));
    let bare = prepared(&without(ROGUE, MASK_OF_FESTERING_MADNESS));
    assert_eq!(added(&with, &bare, "MeleeHitRating"), 12.0);
    assert_eq!(added(&with, &bare, "ShadowResistance"), 5.0);
}

/// The prism gives its 1.2% hit and the totem nothing: neither dummy aura is prepared or dealt.
#[test]
fn prism_of_duality_and_totem_of_elders_are_worn_without_their_auras() {
    let with = prepared(&request(SHAMAN));
    let bare = prepared(&without(SHAMAN, PRISM_OF_DUALITY));
    assert_eq!(added(&with, &bare, "MeleeHitRating"), 12.0);
    let no_totem = prepared(&without(SHAMAN, TOTEM_OF_ELDERS));
    assert_eq!(with["player"]["stats"], no_totem["player"]["stats"]);
    let player = simulate(&with);
    for spell in LEFT_OUT_SPELLS {
        assert!(!names_spell(&with, spell), "{spell}");
        assert!(!names_spell(&player, spell), "{spell}");
    }
}

/// The staff's 94 healing, and Soulrip dealt off the Warlock's harmful spells.
#[test]
fn soulrip_staff_casts_soulrip_on_harmful_spells() {
    // The staff alone, without the enchant this character put on it.
    let mut plain = request(SOULRIP);
    for item in items(&mut plain) {
        if item["id"] == SOULRIP_STAFF {
            item.as_object_mut().unwrap().remove("enchant");
        }
    }
    let plain = prepared(&plain);
    let bare = prepared(&without(SOULRIP, SOULRIP_STAFF));
    // 98 at item level 70 since the item pass of 14 December 2026 (94 at 65).
    assert_eq!(added(&plain, &bare, "HealingPower"), 98.0);
    let with = prepared(&request(SOULRIP));
    assert!(names_spell(&with, SOULRIP_HIT));
    assert!(!names_spell(&bare, SOULRIP_HIT));
    let player = simulate(&with);
    assert!(spell_damage(&player, SOULRIP_HIT) > 0.0);
}

/// Against Undead every Soulrip deals three times as much, against any other type as stated.
#[test]
fn soulrip_triples_against_undead() {
    let multiplier = |prepared: &Value| {
        prepared["player"]["spells"]
            .as_array()
            .unwrap()
            .iter()
            .find(|spell| spell["action_id"]["spell_id"] == SOULRIP_HIT)
            .unwrap_or_else(|| panic!("Soulrip is prepared"))["damage_multiplier"]
            .as_f64()
            .unwrap()
    };
    let undead = prepared(&against(request(SOULRIP), "MobTypeUndead"));
    let demons = prepared(&against(request(SOULRIP), "MobTypeDemon"));
    assert_eq!(multiplier(&undead), 3.0 * multiplier(&demons));
    simulate(&undead);
}

/// 14 at item level 70 since the item pass of 14 December 2026 (13 at 65).
#[test]
fn wand_of_forgotten_wails_gives_fourteen_spell_damage_and_healing() {
    let with = prepared(&request(PRIEST));
    let bare = prepared(&without(PRIEST, WAND_OF_FORGOTTEN_WAILS));
    assert_eq!(added(&with, &bare, "HealingPower"), 14.0);
    let damage = added(&with, &bare, "SpellDamage");
    assert!(damage >= 14.0, "{damage}");
}

#[test]
fn greathelm_of_the_colossus_gives_hit_and_no_bonus_armor() {
    let with = prepared(&request(GREATHELM));
    let bare = prepared(&without(GREATHELM, GREATHELM_OF_THE_COLOSSUS));
    assert_eq!(added(&with, &bare, "MeleeHitRating"), 10.0);
    // The item pass of 14 December 2026 traded its 230 bonus armor for 23 Stamina.
    assert_eq!(added(&with, &bare, "BonusArmor"), 0.0);
    assert!(added(&with, &bare, "Stamina") >= 23.0);
}

/// Against Undead the necklace adds 51 attack power, melee and ranged, and 30 spell damage (42
/// and 23 until the item pass of 14 December 2026);
/// against Demons, nothing.
#[test]
fn gharalis_nightmare_adds_power_against_undead_alone() {
    let undead = prepared(&against(request(PALADIN), "MobTypeUndead"));
    let effect = mob_type_bonus(&undead, "Gharalis' Nightmare").expect("the Undead bonus");
    assert_eq!(effect["attack_power"], 51.0);
    assert_eq!(effect["ranged_attack_power"], 51.0);
    assert_eq!(effect["spell_damage"], 30.0);
    simulate(&undead);
    let demons = prepared(&against(request(PALADIN), "MobTypeDemon"));
    assert!(mob_type_bonus(&demons, "Gharalis' Nightmare").is_none());
}

/// The shield in a Warrior's off hand gives 12 Defense and its block value, and no damage on a
/// block.
#[test]
fn bulwark_of_lost_seasons_is_worn_without_its_block_damage() {
    let mut with = request(GREATHELM);
    items(&mut with)[15] = json!({"id": BULWARK_OF_LOST_SEASONS});
    let with = prepared(&with);
    for spell in LEFT_OUT_SPELLS {
        assert!(!names_spell(&with, spell), "{spell}");
    }
    simulate(&with);
}
