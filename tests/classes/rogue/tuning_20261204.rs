//! Blizzard's WoW Forever Rogue tuning of 4 December 2026 ("Class Tuning Incoming - December 4,
//! 7"), live hotfix push 114623 on client 1.60.1.71309 (5 December 2026), under Forever's rules:
//!
//! - Eviscerate 11% more, Garrote and Rupture 18%, Instant Poison 20%, Deadly Poison 35%.
//! - Mutilate 100% weapon damage (was 90%) and 50% more against a poisoned target (was 20%).
//! - Aggression 10/20/30% on Sinister Strike and Eviscerate (was 5/10/15%).
//! - Hemorrhage 145% weapon damage, 210% with a dagger (were 100% and 145%), and 40% more Rupture
//!   and Garrote damage on its target (was 15%).
//! - Boot Knife's trigger also takes 10 Energy off the next finishing move.
//! - Death Mark's cap 50% higher.
//! - Dual Wield Specialization 50/100% (was 25/50%), in the push's rows and a tester's in-game
//!   tooltip though not in the post.
//!
//! The fixtures are the live Rogue board requests of 6 December 2026 (120 sec, one target).

use forever_engine::{
    contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn request(spec: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "fixtures/rogue-tuning-20261204/{spec}-rogue.request.json"
    ));
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn prepare(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

fn forever(spec: &str) -> Value {
    prepare(&request(spec), Rules::Forever)
}

fn effect<'a>(prepared: &'a Value, kind: &str) -> &'a Value {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == kind)
        .unwrap_or_else(|| panic!("no {kind} effect"))
}

fn number(value: &Value, field: &str) -> f64 {
    value[field]
        .as_f64()
        .unwrap_or_else(|| panic!("no {field} in {value}"))
}

/// The prepared spell whose action matches `pick`.
fn spell(prepared: &Value, pick: impl Fn(&Value) -> bool) -> &Value {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|spell| pick(&spell["action_id"]))
        .expect("the spell is prepared")
}

fn by_id(id: i64) -> impl Fn(&Value) -> bool {
    move |action| action["spell_id"] == id && action.get("tag").is_none()
}

fn simulate(mut prepared: Value, iterations: u32, log: bool) -> Value {
    prepared["sim"]["iterations"] = json!(iterations);
    prepared["sim"]["debug_first_iteration"] = json!(log);
    let typed: PreparedV2 = serde_json::from_value(prepared).unwrap();
    simulate_prepared(&typed).unwrap().result
}

/// Eviscerate rank 8, the rank a level 60 rogue knows: 107 and 168 a Combo Point (were 96 and
/// 151). The reference's rows are `prepare::hotfix_113554`'s unit test.
#[test]
fn eviscerate_deals_eleven_percent_more() {
    let prepared = forever("combat");
    let eviscerate = effect(&prepared, "eviscerate");
    assert_eq!(eviscerate["spell_id"], 11300);
    assert_eq!(number(eviscerate, "damage_average"), 107.0);
    assert_eq!(number(eviscerate, "combo_point_damage"), 168.0);
}

/// Aggression 3/3 adds 30% to Sinister Strike and Eviscerate (was 15%), beside Coup de Grace's
/// 20% on Eviscerate.
#[test]
fn aggression_raises_sinister_strike_and_eviscerate_thirty_percent() {
    let prepared = forever("combat");
    let additive = |id| number(spell(&prepared, by_id(id)), "damage_multiplier_additive");
    assert!((additive(11294) - 1.3).abs() < 1e-12, "{}", additive(11294));
    assert!((additive(11300) - 1.5).abs() < 1e-12, "{}", additive(11300));
}

/// Dual Wield Specialization 2/2 doubles the off hand's damage (was 50% more), so the off hand
/// hits for its whole weapon damage.
#[test]
fn dual_wield_specialization_doubles_the_off_hand() {
    let prepared = forever("combat");
    let off_hand = spell(&prepared, |action| {
        action["other_id"] == "OtherActionAttack" && action["tag"] == 2
    });
    assert_eq!(number(off_hand, "damage_multiplier_additive"), 2.0);
}

/// Garrote rank 6 ticks for 109 (was 92), Rupture rank 6 for 41 and 5.58 a Combo Point (were 35
/// and 4.73), and Hemorrhage's debuff raises both 40% (was 15%).
#[test]
fn bleeds_tick_eighteen_percent_harder() {
    let prepared = forever("subtlety");
    assert_eq!(number(effect(&prepared, "garrote"), "tick_damage"), 109.0);
    let rupture = effect(&prepared, "rupture");
    assert_eq!(number(rupture, "tick_damage"), 41.0);
    assert_eq!(
        number(rupture, "damage_per_combo_point"),
        f64::from(5.58_f32)
    );
    assert_eq!(number(rupture, "hemorrhage_multiplier"), 1.4);
}

/// Instant Poison rank 6 rolls 91 to 121 (was Go's 76 to 100) and Deadly Poison rank 4, which
/// Forever's rogue brews, ticks for 24 (was 18).
#[test]
fn poisons_hit_harder() {
    let prepared = forever("assassination");
    let instant = effect(&prepared, "instant_poison");
    assert_eq!(number(instant, "min_damage").floor(), 91.0);
    assert_eq!(number(instant, "max_damage").ceil(), 121.0);
    assert_eq!(
        number(effect(&prepared, "deadly_poison"), "tick_damage"),
        24.0
    );
}

/// Mutilate's hand strikes deal 100% weapon damage (was 90%) and 50% more against a poisoned
/// target (was 20%).
#[test]
fn mutilate_strikes_harder_on_poisoned_targets() {
    let mutilate = effect(&forever("assassination"), "mutilate").clone();
    assert_eq!(number(&mutilate, "weapon_share"), 1.0);
    assert_eq!(number(&mutilate, "poison_bonus"), 0.5);
}

/// Hemorrhage with a main hand dagger deals 210% weapon damage (was 145%); without one 145%
/// (was 100%).
#[test]
fn hemorrhage_deals_more_weapon_damage() {
    let prepared = forever("subtlety");
    assert_eq!(
        number(spell(&prepared, by_id(16511)), "damage_multiplier"),
        2.1
    );
    // The same rogue with the Combat request's main hand, Ironfoe (a mace).
    let mut mace = request("subtlety");
    let main_hand =
        request("combat")["raid"]["parties"][0]["players"][0]["equipment"]["items"][12].clone();
    assert_eq!(main_hand["id"], 11684);
    mace["raid"]["parties"][0]["players"][0]["equipment"]["items"][12] = main_hand;
    let prepared = prepare(&mace, Rules::Forever);
    assert_eq!(
        number(spell(&prepared, by_id(16511)), "damage_multiplier"),
        1.45
    );
}

/// Death Mark's cap is 1.5 times what it was. Over the same fights, with the stored damage
/// unchanged, the releases deal more, and never more than 50% more.
#[test]
fn death_mark_cap_is_half_again_as_high() {
    let prepared = forever("subtlety");
    assert_eq!(
        number(effect(&prepared, "death_mark"), "cap_multiplier"),
        1.5
    );
    let mut before = prepared.clone();
    for effect in before["effects"].as_array_mut().unwrap() {
        if effect["kind"] == "death_mark" {
            effect.as_object_mut().unwrap().remove("cap_multiplier");
        }
    }
    let released = |result: &Value| -> f64 {
        result["raidMetrics"]["parties"][0]["players"][0]["actions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|action| action["id"]["spellId"] == 1325758)
            .flat_map(|action| action["targets"].as_array().unwrap())
            .map(|target| target["damage"].as_f64().unwrap_or(0.0))
            .sum()
    };
    let old = released(&simulate(before, 20, false));
    let new = released(&simulate(prepared, 20, false));
    assert!(old > 0.0);
    assert!(
        new > old * 1.05 && new <= old * 1.5 + 1e-6,
        "{old} to {new}"
    );
}

/// Boot Knife 5/5 makes every landed Shank leave 1329285's buff, which the next finisher spends,
/// paying 10 Energy less. Over a logged fight each buff gained is followed by a finisher that
/// fades it, or by the next trigger refreshing it, or by its 10 sec running out.
#[test]
fn boot_knife_takes_ten_energy_off_the_next_finisher() {
    let prepared = forever("subtlety");
    let shank = effect(&prepared, "shank");
    assert_eq!(shank["boot_knife_aura"], "Boot Knife");
    assert_eq!(number(shank, "boot_knife_cost_reduction"), 10.0);
    let finishers: Vec<&str> = shank["boot_knife_class_spells"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap())
        .collect();
    assert_eq!(
        finishers,
        [
            "eviscerate",
            "expose_armor",
            "rupture",
            "slice_and_dice",
            "kidney_shot",
            "death_mark"
        ]
    );

    let logs = simulate(prepared.clone(), 1, true)["logs"]
        .as_str()
        .unwrap()
        .to_string();
    let gained = logs
        .lines()
        .filter(|line| line.contains("Aura gained: {SpellID: 1329285}"))
        .count();
    let faded = logs
        .lines()
        .filter(|line| line.contains("Aura faded: {SpellID: 1329285}"))
        .count();
    assert!(gained > 0, "Boot Knife never triggered");
    assert!(faded > 0, "no finisher spent Boot Knife");

    // Without the buff the same fights spend more Energy on the finishers: dropping the aura
    // from the effect leaves Boot Knife's combo points only.
    let mut without = prepared.clone();
    for effect in without["effects"].as_array_mut().unwrap() {
        if effect["kind"] == "shank" {
            let object = effect.as_object_mut().unwrap();
            object.remove("boot_knife_aura");
            object.remove("boot_knife_cost_reduction");
            object.remove("boot_knife_class_spells");
        }
    }
    let dps = |result: &Value| result["raidMetrics"]["dps"]["avg"].as_f64().unwrap();
    let with = dps(&simulate(prepared, 50, false));
    let without = dps(&simulate(without, 50, false));
    assert!(with > without, "{without} to {with}");
}
