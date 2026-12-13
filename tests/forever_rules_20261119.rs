//! Forever's rules from public Forever combat logs on forever.warcraftlogs.com of 11 to 18
//! November 2026 (clients 1.60.1.70938 and 70959) and the live item tooltip:
//!
//! - Spell Piercing past the target's resistance is rolled a hit, as the partial resist roll
//!   turned over: a direct hit gains a tenth or two tenths of its damage around an average of
//!   piercing / (piercing + 8 x caster level + 19), and nothing while that share is under 1%.
//!   18 casters in 45 dungeon reports of 14 to 18 November: 1,114 non-crit hits gained a tenth,
//!   590 two tenths and 27 three. A damage over time tick gains nothing (Shadow Word: Pain 0 of
//!   1,315, Curse of Agony 0 of 658, Corruption 0 of 454) save those of the spells meeting the
//!   full resistance (Devouring Plague 59 of 461, Hellfire 179 of 415, Mind Flay and Insect
//!   Swarm after 19 November). Landed binary spells gained nothing before the 19 November
//!   hotfix and gain since (docs/forever-spell-piercing-2026-11-28.md). Totems' attacks gain
//!   nothing.
//! - Puncture Armor (Bashguuder, Rivenspike) and Armor Shatter (Annihilator) never land beside
//!   Faerie Fire or Curse of Recklessness: 0 applications in 14,568 hits of 12 wearers on targets
//!   under either, against 1,523 in 72,420 on targets under neither.
//! - Waveslicer (18324) rolls 1.95 times a minute: 910 procs in 9,170 landed hits of 5 wearers.
//! - The Lion Horn of Stormwind (14557) rolls 5% by default. The tooltip doubles that chance
//!   in Strongholds and Cities, matching the 10% stored in spell 20847.
//!
//! The Go reference keeps its own rules.

use forever_engine::{prepare_json_with, simulate_prepared, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

const ARCANE_BLAST: i64 = 1239700;
const ARCANE_WRATH: i64 = 1326082;
const MIND_FLAY: i64 = 18807;
const SHADOW_WORD_PAIN: i64 = 10894;
const DEVOURING_PLAGUE: i64 = 19280;
const PUNCTURE_ARMOR: i64 = 17315;

/// A live board request of 19 November 2026, which Forever's rules prepare as it is.
fn board(name: &str, iterations: u32) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "fixtures/mage/prepared-v2/board-{name}-20261119.request.json"
    ));
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(iterations);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    request
}

fn prepared(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

fn run(prepared: &Value) -> Value {
    let prepared = serde_json::from_value(prepared.clone()).unwrap();
    simulate_prepared(&prepared).unwrap().result
}

/// The prepared fight with the player's Spell Piercing set.
fn with_piercing(prepared: &Value, piercing: f64) -> Value {
    let mut prepared = prepared.clone();
    prepared["player"]["stats"]["SpellPiercing"] = json!(piercing);
    prepared
}

/// The flags of the player's spell with this id.
fn flags(prepared: &Value, spell_id: i64) -> Vec<String> {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|spell| spell["action_id"]["spell_id"] == spell_id)
        .unwrap_or_else(|| panic!("spell {spell_id} is registered"))["flags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|flag| flag.as_str().unwrap().to_string())
        .collect()
}

/// The damage a spell dealt over the run, every tag of it.
fn damage(result: &Value, spell_id: i64) -> f64 {
    result["raidMetrics"]["parties"][0]["players"][0]["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"]["spellId"] == spell_id)
        .flat_map(|action| action["targets"].as_array().unwrap().iter())
        .map(|target| target["damage"].as_f64().unwrap_or(0.0))
        .sum()
}

fn armor_debuff(prepared: &Value) -> &Value {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "armor_debuff_proc")
        .expect("the weapon's armor debuff proc")
}

/// The seconds a fight the target carried Puncture Armor.
fn puncture_armor_uptime(result: &Value) -> f64 {
    result["encounterMetrics"]["targets"][0]["auras"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|aura| aura["id"]["spellId"] == PUNCTURE_ARMOR)
        .map(|aura| aura["uptimeSecondsAvg"].as_f64().unwrap_or(0.0))
        .fold(0.0, f64::max)
}

// ---------------------------------------------------------------------------------------------
// Spell Piercing.
// ---------------------------------------------------------------------------------------------

/// The prepared target rolls Spell Piercing under Forever's rules; binary spells take no flag,
/// and Devouring Plague's and Mind Flay's ticks are flagged to gain as hits do.
#[test]
fn piercing_flags_follow_the_logs() {
    let mage = prepared(&board("arcane-mage", 1), Rules::Forever);
    assert_eq!(mage["target"]["spell_piercing_rolls"], true);
    let none = "SpellFlagNoPiercingBonus".to_string();
    let ticks = "SpellFlagPiercingTicks".to_string();
    // Frostbolt rank 11, binary, Arcane Wrath, Arcane Blast, Arcane Explosion and Fire Blast.
    for spell in [25304, ARCANE_WRATH, ARCANE_BLAST, 10202, 10199] {
        assert!(!flags(&mage, spell).contains(&none), "{spell}");
    }

    let priest = prepared(&board("shadow-priest", 1), Rules::Forever);
    // Shadow Word: Death rank 4.
    assert!(!flags(&priest, 1309636).contains(&none));
    assert!(flags(&priest, MIND_FLAY).contains(&ticks));
    assert!(flags(&priest, DEVOURING_PLAGUE).contains(&ticks));
    assert!(!flags(&priest, SHADOW_WORD_PAIN).contains(&ticks));
    assert!(!flags(&priest, SHADOW_WORD_PAIN).contains(&none));
}

/// With 60 Spell Piercing a direct hit averages 60 / 559 more damage, 10.7%, well under the
/// reference's 60 / 315; a landed Arcane Wrath, binary, gains the same.
#[test]
fn a_direct_hit_rolls_piercing_binary_or_not() {
    let prepared = prepared(&board("arcane-mage", 1500), Rules::Forever);
    let without = run(&with_piercing(&prepared, 0.0));
    let with = run(&with_piercing(&prepared, 60.0));
    let expected = 1.0 + 60.0 / (60.0 + 8.0 * 60.0 + 19.0);
    let blast = damage(&with, ARCANE_BLAST) / damage(&without, ARCANE_BLAST);
    assert!((blast - expected).abs() < 0.025, "Arcane Blast: {blast}");
    let wrath = damage(&with, ARCANE_WRATH) / damage(&without, ARCANE_WRATH);
    assert!((wrath - expected).abs() < 0.03, "Arcane Wrath: {wrath}");
}

/// Shadow Word: Pain's ticks gain nothing from 60 Spell Piercing; Mind Flay's and Devouring
/// Plague's ticks meet the full resistance and gain the 10.7%.
#[test]
fn ticks_gain_only_at_the_full_resistance() {
    let prepared = prepared(&board("shadow-priest", 1500), Rules::Forever);
    let without = run(&with_piercing(&prepared, 0.0));
    let with = run(&with_piercing(&prepared, 60.0));
    let ratio = |spell| damage(&with, spell) / damage(&without, spell);
    let expected = 1.0 + 60.0 / (60.0 + 8.0 * 60.0 + 19.0);
    let pain = ratio(SHADOW_WORD_PAIN);
    assert!((pain - 1.0).abs() < 0.02, "Shadow Word: Pain: {pain}");
    let flay = ratio(MIND_FLAY);
    assert!((flay - expected).abs() < 0.03, "Mind Flay: {flay}");
    let plague = ratio(DEVOURING_PLAGUE);
    assert!(
        (plague - expected).abs() < 0.03,
        "Devouring Plague: {plague}"
    );
}

/// 5 Spell Piercing at level 60 is a share of 5 / 504, under 1%, and draws nothing: the fight
/// reads as it does with none. 6 (6 / 505) rolls.
#[test]
fn a_share_under_one_percent_pays_nothing() {
    let prepared = prepared(&board("arcane-mage", 20), Rules::Forever);
    let none = run(&with_piercing(&prepared, 0.0));
    assert_eq!(none, run(&with_piercing(&prepared, 5.0)));
    assert_ne!(none, run(&with_piercing(&prepared, 6.0)));
}

/// A fight with no Spell Piercing draws no piercing roll: it reads the same whichever way
/// piercing would be counted.
#[test]
fn no_piercing_changes_nothing() {
    let prepared = prepared(&board("shadow-priest", 50), Rules::Forever);
    let mut fight = with_piercing(&prepared, 0.0);
    let rolled = run(&fight);
    fight["target"]["spell_piercing_rolls"] = json!(false);
    assert_eq!(rolled, run(&fight));
}

// ---------------------------------------------------------------------------------------------
// Puncture Armor.
// ---------------------------------------------------------------------------------------------

/// The Fury board wears Bashguuder and fights under the raid's Faerie Fire and Curse of
/// Recklessness: Puncture Armor never lands.
#[test]
fn puncture_armor_never_lands_beside_faerie_fire() {
    let request = board("warrior", 200);
    let prepared = prepared(&request, Rules::Forever);
    let blocked: Vec<&str> = armor_debuff(&prepared)["blocked_by"]
        .as_array()
        .expect("the debuff names what blocks it")
        .iter()
        .map(|label| label.as_str().unwrap())
        .collect();
    assert!(blocked.contains(&"Faerie Fire (External)"), "{blocked:?}");
    assert!(
        blocked.contains(&"Curse of Recklessness (External)"),
        "{blocked:?}"
    );
    assert_eq!(puncture_armor_uptime(&run(&prepared)), 0.0);
}

/// Without either debuff on the target, Puncture Armor lands as before, beside Sunder Armor.
#[test]
fn puncture_armor_lands_beside_sunder_armor() {
    let mut request = board("warrior", 200);
    request["raid"]["debuffs"]["faerieFire"] = json!(false);
    request["raid"]["debuffs"]["curseOfRecklessness"] = json!(false);
    assert_eq!(request["raid"]["debuffs"]["sunderArmor"], true);
    let prepared = prepared(&request, Rules::Forever);
    let uptime = puncture_armor_uptime(&run(&prepared));
    assert!(uptime > 30.0, "{uptime}");
}

// ---------------------------------------------------------------------------------------------
// Waveslicer and The Lion Horn of Stormwind.
// ---------------------------------------------------------------------------------------------

/// The Fury board's main hand weapon's position in its equipment list, with the off hand after
/// it; preparation places an item by its type.
const MAIN_HAND: usize = 12;

/// Waveslicer rolls 1.95 times a minute of its 3.1 s speed, in place of the 1.08 assumed for a
/// chance on hit the client states no rate for.
#[test]
fn waveslicer_rolls_its_measured_rate() {
    let mut request = board("warrior", 1);
    let equipment = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap();
    equipment[MAIN_HAND] = json!({ "id": 18324 });
    equipment.remove(MAIN_HAND + 1);
    let prepared = prepared(&request, Rules::Forever);
    let speed = prepared["melee"]["main_hand"]["swing_speed"]
        .as_f64()
        .unwrap();
    assert_eq!(speed, 3.1);
    let proc = prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| {
            effect["trigger_aura"]
                .as_str()
                .is_some_and(|aura| aura.contains("Waveslicer"))
        })
        .expect("Waveslicer's chance on hit");
    let chances = proc["chances"].as_array().unwrap();
    assert!(!chances.is_empty());
    for chance in chances {
        let chance = chance["chance"].as_f64().unwrap();
        assert!((chance - 1.95 * 3.1 / 60.0).abs() < 1e-9, "{chance}");
    }
}

/// The proc of The Lion Horn of Stormwind on a tank who wears it.
fn lion_horn_chance(mut request: Value, rules: Rules) -> f64 {
    request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": 14557 }));
    let prepared = prepared(&request, rules);
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["trigger_aura"] == "The Lion Horn of Stormwind")
        .expect("the Lion Horn's proc")["proc_chance"]
        .as_f64()
        .unwrap()
}

/// The Lion Horn of Stormwind rolls 5% on a hit the Protection board takes, half the row's 10%.
#[test]
fn the_lion_horn_rolls_half_its_row() {
    let chance = lion_horn_chance(board("protection-warrior", 1), Rules::Forever);
    assert_eq!(chance, 0.05);
}

/// Only the named terrain doubles the 5% chance. The default fight has no area.
#[test]
fn the_lion_horn_doubles_in_strongholds_and_cities() {
    for (area, expected) in [
        ("AreaTypeForestGrassland", 0.05),
        ("AreaTypeStrongholdsCities", 0.10),
    ] {
        let mut request = board("protection-warrior", 1);
        request["encounter"]["areaTypes"] = json!([area]);
        assert_eq!(
            lion_horn_chance(request, Rules::Forever),
            expected,
            "{area}"
        );
    }
}

/// The reference keeps the row's 10%.
#[test]
fn the_reference_keeps_the_lion_horns_row() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/mage/prepared-v2/production-protection-warrior-3-targets.request.json");
    let request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(lion_horn_chance(request, Rules::GoReference), 0.1);
}

/// A request fixture prepared under Forever's rules.
fn fixture(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    prepared(&request, Rules::Forever)
}

/// Whether every registered spell of this class spell carries the flag, and there is one.
fn class_spell_flagged(prepared: &Value, class_spell: &str, flag: &str) -> bool {
    let spells: Vec<&Value> = prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|spell| spell["class_spell"] == class_spell)
        .collect();
    !spells.is_empty()
        && spells
            .iter()
            .all(|spell| spell["flags"].as_array().unwrap().iter().any(|f| f == flag))
}

/// Hurricane's waves and the totems' attacks take no bonus; Insect Swarm's ticks meet the full
/// resistance (WCL count of 28 November 2026: Hurricane 0 of 10,951 hits, Searing Totem's
/// attack 0 of 1,005, Magma Totem 0 of 7,398, Insect Swarm's ticks 318 of 3,245 against 317
/// expected).
#[test]
fn hurricane_and_totems_take_none_insect_swarm_ticks_do() {
    let none = "SpellFlagNoPiercingBonus";
    let ticks = "SpellFlagPiercingTicks";
    let druid = fixture("fixtures/mage/prepared-v2/balance-druid-multidot-3-targets.request.json");
    assert!(class_spell_flagged(&druid, "hurricane", none));
    assert!(class_spell_flagged(&druid, "insect_swarm", ticks));
    assert!(!class_spell_flagged(&druid, "moonfire", ticks));
    let shaman = fixture("fixtures/mage/prepared-v2/production-elemental-shaman.request.json");
    assert!(class_spell_flagged(&shaman, "searing_totem", none));
    assert!(!class_spell_flagged(&shaman, "lightning_bolt", none));
}
