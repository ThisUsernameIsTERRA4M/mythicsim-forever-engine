//! Blizzard's WoW Forever Rogue tuning of 4 December 2026 ("Class Tuning Incoming - December 4,
//! 7"), live hotfix push 114623 on client 1.60.1.71309 (5 December 2026), under Forever's rules:
//!
//! - Eviscerate 11% more, Garrote and Rupture 18%, Instant Poison 20%, Deadly Poison 35%, and
//!   each spell's attack power share raised with its base (Forever combat logs from 05:15 UTC on
//!   5 December 2026, counted in `docs/mechanics.md`).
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

/// The attack power shares rose with the base damage. Level 60 rogues' hits in Forever combat
/// logs after the push read Eviscerate at 0.0325 of attack power a Combo Point (0.0288 before),
/// Garrote at 0.0347 a tick (0.0286), Rupture at 0.034 a tick from three Combo Points, Instant
/// Poison at 0.011 (0.0089) and Deadly Poison at 0.0118 a tick and stack (0.0087). The reference
/// keeps Go's literals (`the_reference_keeps_its_attack_power_shares` in the tests of the notes
/// of 2 November).
#[test]
fn attack_power_shares_rise_with_the_base_damage() {
    for (spec, kind, field, pushed) in [
        (
            "combat",
            "eviscerate",
            "attack_power_per_combo_point",
            0.0325,
        ),
        ("subtlety", "garrote", "attack_power_share", 0.0347),
        (
            "assassination",
            "instant_poison",
            "attack_power_share",
            0.011,
        ),
        (
            "assassination",
            "deadly_poison",
            "attack_power_share",
            0.0118,
        ),
    ] {
        assert_eq!(
            number(effect(&forever(spec), kind), field),
            pushed,
            "{kind}"
        );
    }
    assert_eq!(
        effect(&forever("subtlety"), "rupture")["attack_power_shares"],
        json!([0.0, 0.0113, 0.0227, 0.034, 0.034, 0.034])
    );
}

/// Over the same fights each spell deals more with its raised share than with the share of
/// before the push, and nothing else moves: the prepared request differs in the shares alone.
#[test]
fn raised_shares_deal_more_damage() {
    for (spec, kind, field, before, spell_ids) in [
        (
            "combat",
            "eviscerate",
            "attack_power_per_combo_point",
            json!(0.03),
            vec![11300],
        ),
        (
            "subtlety",
            "garrote",
            "attack_power_share",
            json!(0.03),
            vec![11290],
        ),
        (
            "subtlety",
            "rupture",
            "attack_power_shares",
            json!([0.0, 0.01, 0.02, 0.03, 0.03, 0.03]),
            vec![11275],
        ),
        (
            "assassination",
            "instant_poison",
            "attack_power_share",
            json!(0.01),
            vec![11340],
        ),
        // The poison's ticks are booked under rank V's dot, 25347.
        (
            "assassination",
            "deadly_poison",
            "attack_power_share",
            json!(0.009),
            vec![25347],
        ),
    ] {
        let prepared = forever(spec);
        let mut old = prepared.clone();
        for effect in old["effects"].as_array_mut().unwrap() {
            if effect["kind"] == kind {
                effect[field] = before.clone();
            }
        }
        let dealt = |result: &Value| -> f64 {
            result["raidMetrics"]["parties"][0]["players"][0]["actions"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|action| {
                    spell_ids
                        .iter()
                        .any(|id| action["id"]["spellId"] == json!(id))
                })
                .flat_map(|action| action["targets"].as_array().unwrap())
                .map(|target| target["damage"].as_f64().unwrap_or(0.0))
                .sum()
        };
        let before = dealt(&simulate(old, 30, false));
        let after = dealt(&simulate(prepared, 30, false));
        assert!(before > 0.0, "{kind} deals no damage in the {spec} request");
        assert!(
            after > before && after < before * 1.15,
            "{kind}: {before} to {after}"
        );
    }
}

/// Aggression 3/3 adds 30% to Sinister Strike and Eviscerate (was 15%), and Coup de Grace's 20%
/// multiplies Eviscerate beside it: 1.3 x 1.2 = 1.56, not 1.5. A free fit of 8,488 Eviscerates
/// by 138 level 60 rogues with both talents at 3/3 (Forever combat logs after the push) reads
/// the factor at 1.55 on the base alone and 1.60 on base and Combo Points together. The
/// reference adds the two.
#[test]
fn aggression_raises_sinister_strike_and_eviscerate_thirty_percent() {
    let prepared = forever("combat");
    let additive = |id| number(spell(&prepared, by_id(id)), "damage_multiplier_additive");
    let multiplier = |prepared: &Value, id| {
        spell(prepared, by_id(id))["damage_multiplier"]
            .as_f64()
            .unwrap_or(1.0)
    };
    assert!((additive(11294) - 1.3).abs() < 1e-12, "{}", additive(11294));
    assert!((additive(11300) - 1.3).abs() < 1e-12, "{}", additive(11300));
    // Sinister Strike has Aggression alone, so whatever else multiplies the rogue's strikes is
    // on both and the ratio is Coup de Grace's.
    let coup_de_grace = multiplier(&prepared, 11300) / multiplier(&prepared, 11294);
    assert!((coup_de_grace - 1.2).abs() < 1e-12, "{coup_de_grace}");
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

/// A finisher that is dodged, parried or misses still spends Boot Knife's charge, and the
/// refund is 80% of the cost it paid, the lowered one: the charge fades as the finisher is cast,
/// before its hit rolls. The first seeds are searched for a fight with such a finisher.
#[test]
fn an_avoided_finisher_spends_boot_knife_and_refunds_the_lowered_cost() {
    // Eviscerate, Rupture and Kidney Shot, the finishers that roll a hit: their rank and Energy.
    let finishers = [(11300, 35.0), (11275, 25.0), (8643, 25.0)];
    let prepared = forever("subtlety");
    let mut checked = 0;
    for seed in 1..=40 {
        let mut seeded = prepared.clone();
        seeded["sim"]["seed"] = json!(seed);
        let logs = simulate(seeded, 1, true)["logs"]
            .as_str()
            .unwrap()
            .to_string();
        let lines: Vec<&str> = logs.lines().collect();
        let mut charged = false;
        for (index, line) in lines.iter().enumerate() {
            if line.contains("Aura gained: {SpellID: 1329285}")
                || line.contains("Aura refreshed: {SpellID: 1329285}")
            {
                charged = true;
            }
            let cast = finishers
                .iter()
                .find(|(id, _)| line.contains(&format!("Casting {{SpellID: {id}, Tag:")));
            if let (true, Some((id, cost))) = (charged, cast) {
                let time = line.split(']').next().unwrap();
                let same_time: Vec<&str> = lines[index..]
                    .iter()
                    .take_while(|next| next.starts_with(time))
                    .copied()
                    .collect();
                let avoided = same_time.iter().any(|next| {
                    next.contains(&format!("{{SpellID: {id}, Tag:"))
                        && ["} Miss", "} Dodge", "} Parry"]
                            .iter()
                            .any(|outcome| next.contains(outcome))
                });
                if avoided {
                    let paid = cost - 10.0;
                    assert!(
                        line.contains(&format!("(Cost = {paid:.3},")),
                        "the charged finisher costs {paid}: {line}"
                    );
                    assert!(
                        same_time
                            .iter()
                            .any(|next| next.contains("Aura faded: {SpellID: 1329285}")),
                        "the avoided finisher keeps the charge at {time}]"
                    );
                    let refund = format!("Gained {:.3} energy from {{OtherID: 8}}", 0.8 * paid);
                    assert!(
                        same_time.iter().any(|next| next.contains(&refund)),
                        "no refund of 80% of {paid} at {time}]"
                    );
                    checked += 1;
                }
            }
            if line.contains("Aura faded: {SpellID: 1329285}") {
                charged = false;
            }
        }
        if checked > 0 {
            break;
        }
    }
    assert!(checked > 0, "no avoided finisher under Boot Knife's charge");
}
