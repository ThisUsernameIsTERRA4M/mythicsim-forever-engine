//! The Druid, Paladin, Priest and Shaman lines of Blizzard's WoW Forever class tuning of 4
//! December 2026 ("Class Tuning Incoming - December 4, 7"), live as hotfix pushes 114623 and
//! 114696 on client 1.60.1.71309 (5 December 2026), under Forever's rules. The rows are
//! `prepare::hotfix_113554`'s unit test; these check what the boards' requests prepare and sim.
//!
//! The fixtures are the live board requests of 6 December 2026 (120 sec, one target).

use forever_engine::{
    contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn request(board: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "fixtures/class-tuning-20261204/{board}.request.json"
    ));
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn prepare(board: &str, rules: Rules) -> Value {
    prepare_json_with(request(board).to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"))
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

/// The prepared spell of this spell id, untagged.
fn spell(prepared: &Value, id: i64) -> &Value {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|spell| {
            spell["action_id"]["spell_id"] == id && spell["action_id"].get("tag").is_none()
        })
        .unwrap_or_else(|| panic!("spell {id} is prepared"))
}

fn simulate(mut prepared: Value, iterations: u32) -> Value {
    prepared["sim"]["iterations"] = json!(iterations);
    let typed: PreparedV2 = serde_json::from_value(prepared).unwrap();
    simulate_prepared(&typed).unwrap().result
}

/// The player's damage with this spell id and its hits, over every target.
fn spell_damage(result: &Value, id: i64) -> (f64, f64) {
    result["raidMetrics"]["parties"][0]["players"][0]["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"]["spellId"] == id)
        .flat_map(|action| action["targets"].as_array().unwrap())
        .fold((0.0, 0.0), |(damage, hits), target| {
            (
                damage + target["damage"].as_f64().unwrap_or(0.0),
                hits + target["hits"].as_f64().unwrap_or(0.0)
                    + target["crits"].as_f64().unwrap_or(0.0),
            )
        })
}

/// Lacerate 20% weapon damage a stack (was 10%), and the bear's threat: Maul 1.2, Lacerate's hit
/// 1.5 and bleed 2.3, Primal Bite 2.1 (were 1.75, 3.33 and 1.5).
#[test]
fn bear_lacerate_and_threat() {
    let live = prepare("feral-bear-druid", Rules::Forever);
    assert_eq!(
        number(effect(&live, "lacerate"), "weapon_share_per_stack"),
        0.2
    );
    let threat = |prepared: &Value, id| number(spell(prepared, id), "threat_multiplier");
    // Lacerate rank 5's bleed, its weapon hit, Primal Bite rank 3, Maul rank 7.
    assert_eq!(
        [1_235_827, 414_647, 1_238_070, 9881].map(|id| threat(&live, id)),
        [2.3, 1.5, 2.1, 1.2]
    );
}

/// The prepared spell of this spell id and tag.
fn tagged(prepared: &Value, id: i64, tag: i64) -> &Value {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|spell| spell["action_id"]["spell_id"] == id && spell["action_id"]["tag"] == tag)
        .unwrap_or_else(|| panic!("spell {id} tag {tag} is prepared"))
}

fn close(value: f64, want: f64) -> bool {
    (value - want).abs() < 1e-6
}

/// Righteous Fury 80% threat (was 33%), Improved Righteous Fury 3/3 12% less damage taken (was
/// 9%), Holy Shield rank 4 181 and 0.065 (were 221 and 0.08), Seal of Fury rank 7 29 and 0.082
/// (were 35 and 0.10) with a 100% shield (was 50%), Judgement of Fury rank 7 131 at level 60
/// and 0.352 (were 160 and 0.429).
#[test]
fn protection_paladin_rows() {
    let live = prepare("holy-protection-paladin", Rules::Forever);
    assert_eq!(
        number(effect(&live, "righteous_fury"), "all_threat_multiplier"),
        1.8
    );
    let damage_taken = effect(&live, "pseudo_stat_auras")["auras"]
        .as_array()
        .unwrap()
        .iter()
        .find(|aura| aura["aura"] == "Righteous Fury")
        .map(|aura| number(aura, "multiplier"))
        .unwrap();
    assert!(close(damage_taken, 0.88), "{damage_taken}");
    assert_eq!(
        number(&effect(&live, "holy_shield")["ranks"][0], "damage"),
        181.0
    );
    for id in [20925, 20927, 20928, 1_239_570] {
        assert!(close(
            number(tagged(&live, id, 2), "bonus_coefficient"),
            0.065
        ));
    }
    let fury = &effect(&live, "seal_of_fury")["ranks"][6];
    assert_eq!(number(fury, "proc_damage"), 29.0);
    assert_eq!(number(fury, "shield_share"), 1.0);
    assert!(close(
        number(spell(&live, 20418), "bonus_coefficient"),
        0.082
    ));
    let judgement = spell(&live, 20414);
    assert_eq!(number(&judgement["damage_effect"], "average"), 131.0);
    assert!(close(number(judgement, "bonus_coefficient"), 0.352));
}

/// Holy Shock heals 20% more by rank (137, 187, 276 and 384), and Oath of Light's bonuses are
/// half as much again (600, 175 and 345 at level 60).
#[test]
fn holy_paladin_rows() {
    let live = prepare("holy-paladin", Rules::Forever);
    let heals: Vec<_> = effect(&live, "paladin_heals")["ranks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|rank| rank["heal"] == "holy_shock_heal")
        .map(|rank| {
            (
                rank["spell_id"].as_i64().unwrap(),
                number(rank, "min").round(),
                number(rank, "max").round(),
            )
        })
        .collect();
    assert_eq!(
        heals,
        [
            (1_311_605, 132.0, 142.0),
            (25914, 180.0, 194.0),
            (25913, 266.0, 286.0),
            (25903, 369.0, 399.0)
        ]
    );
    let oath = effect(&live, "oath_of_light");
    assert_eq!(
        ["holy_light", "flash_of_light", "holy_shock"].map(|field| number(oath, field)),
        [600.0, 175.0, 345.0]
    );
}

/// Shadow Weaving 3% a stack (was 2%) and Improved Mind Flay 2/2 35% a tick (was 20%; the post
/// says 25%, the live curve 35%).
#[test]
fn shadow_priest_rows() {
    let live = prepare("shadow-priest", Rules::Forever);
    assert_eq!(
        number(effect(&live, "shadow_weaving"), "damage_per_stack"),
        0.03
    );
    assert_eq!(
        number(effect(&live, "improved_mind_flay"), "ramp_per_tick"),
        0.35
    );
}

/// Call of Thunder halves Lightning Bolt's and Chain Lightning's mana after Convection's 10%
/// (0.9 x 0.5, as combat logs read: 99 mana for a 220 mana bolt), and Lightning Mastery's
/// cooldown is 2 min.
#[test]
fn elemental_shaman_rows() {
    let live = prepare("elemental-shaman", Rules::Forever);
    // Chain Lightning rank 4 (10605) and Lightning Bolt rank 1 (403).
    for id in [10605, 403] {
        let cost = &spell(&live, id)["cost"];
        assert!(close(number(cost, "additive_percent_modifier"), 0.9));
        assert!(close(number(cost, "percent_modifier"), 0.5));
    }
    assert_eq!(
        number(&spell(&live, 16166)["cd"], "duration_ns"),
        120_000_000_000.0
    );
}

/// Maelstrom Weapon 5/5 gives 9% spell hit and each stack 15% more damage on the next Lightning
/// Bolt. The bolt's damage is rolled and priced when its cast completes, before the completed
/// cast spends the stacks, so a bolt that lands after its stacks are gone keeps their bonus.
#[test]
fn maelstrom_weapon_hit_and_bolt_damage() {
    let live = prepare("enhancement-shaman", Rules::Forever);
    // 8% from the board's gear and talents before the push, 9% more from Maelstrom Weapon.
    assert!(close(
        number(&live["player"]["stats"], "SpellHitPercent"),
        17.0
    ));
    assert_eq!(
        number(effect(&live, "maelstrom_weapon"), "damage_per_stack"),
        0.15
    );

    let mut without = live.clone();
    for effect in without["effects"].as_array_mut().unwrap() {
        if effect["kind"] == "maelstrom_weapon" {
            effect.as_object_mut().unwrap().remove("damage_per_stack");
        }
    }
    // Lightning Bolt rank 10, the board's bolt.
    let per_hit = |result: &Value| {
        let (damage, hits) = spell_damage(result, 15208);
        assert!(hits > 0.0);
        damage / hits
    };
    let with = per_hit(&simulate(live, 50));
    let without = per_hit(&simulate(without, 50));
    // Every bolt is cast with at least one stack in this rotation; at least 15% more, on top
    // of Concussion's 5% rather than added to it.
    assert!(with > without * 1.15, "{without} to {with}");
}
