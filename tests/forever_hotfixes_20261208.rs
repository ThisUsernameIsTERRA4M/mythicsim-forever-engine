//! Blizzard's WoW Forever hotfixes of 8 December 2026, under Forever's rules only (the Go
//! reference keeps its own). docs/mechanics.md has the evidence of each.
//!
//! - "Pet auto attack damage reduced by 20%" (Hunter and Warlock): the pets' auto attacks only.
//! - "Fixed a bug where Iceblade Hacker, Warblade of Caer Darrow, Dreadfrost Saber, and the Defias
//!   Enforcer's Garb set bonus could be incorrectly activated by non-damaging attacks": a Sunder
//!   Armor rolls none of them (the Defias five piece is in `forever_client_items_20261112.rs`).
//! - "The Revelation Enchant is no longer incorrectly consumed by the initial cast of Holy Shock
//!   and Light's Vigil": both take the buff's crit, and a vigil's cast leaves it up.
//! - "Touch of the Grave now does 4% of the Undead's maximum health as damage (was 5%) and now
//!   heals for 25% more".

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const SUNDER: i64 = 11597;
const ICEBLADE_HACKER: i64 = 13952;
const ICEBLADE_HIT: i64 = 1298414;
const WARBLADE_OF_CAER_DARROW: i64 = 13982;
const WARBLADE_HIT: i64 = 1298499;
const DREADFROST_SABER: i64 = 274603;
const REVELATION_ENCHANT: i64 = 8217;
/// Holy Shock ranks 1 to 4, their heals, and Light's Vigil's casts and party heals.
const HOLY_SHOCK: [i64; 4] = [1311606, 20473, 20929, 20930];
const HOLY_SHOCK_HEALS: [i64; 4] = [1311605, 25914, 25913, 25903];
const LIGHTS_VIGIL: [i64; 6] = [1310911, 1311590, 1311595, 1310912, 1311591, 1311596];

fn fixture(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(200);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    request
}

fn player(request: &mut Value) -> &mut Value {
    &mut request["raid"]["parties"][0]["players"][0]
}

fn prepared(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

fn simulate(prepared: &Value) -> Value {
    let prepared: PreparedV2 = serde_json::from_value(prepared.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    simulate_prepared(&prepared).unwrap().result
}

fn effect<'a>(prepared: &'a Value, kind: &str) -> &'a Value {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == kind)
        .unwrap_or_else(|| panic!("no {kind} effect"))
}

/// The positions in the player's book of the spells with this id, any tag.
fn positions(prepared: &Value, spell_id: i64) -> Vec<u64> {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .filter(|(_, spell)| spell["action_id"]["spell_id"] == spell_id)
        .map(|(position, _)| position as u64)
        .collect()
}

fn list(effect: &Value, field: &str) -> Vec<u64> {
    effect[field]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_u64().unwrap())
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Pet auto attacks.
// ---------------------------------------------------------------------------------------------

/// The damage multiplier of the first pet's main hand swing that has one.
fn pet_swing_multiplier(prepared: &Value) -> f64 {
    prepared["pets"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|pet| pet["spells"].as_array().unwrap())
        .find(|spell| {
            spell["action_id"]["other_id"] == "OtherActionAttack" && spell["action_id"]["tag"] == 1
        })
        .expect("the pet's swing")["damage_multiplier"]
        .as_f64()
        .unwrap()
}

/// The pet's other spells keep their multiplier.
fn pet_ability_multipliers(prepared: &Value) -> Vec<f64> {
    prepared["pets"][0]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|spell| spell["action_id"]["spell_id"].as_i64().unwrap_or(0) != 0)
        .map(|spell| spell["damage_multiplier"].as_f64().unwrap())
        .collect()
}

#[test]
fn a_hunters_pet_swings_for_a_fifth_less() {
    let request =
        fixture("fixtures/mage/prepared-v2/beast-mastery-hunter-tallstrider.request.json");
    let forever = prepared(&request, Rules::Forever);
    let reference = prepared(&request, Rules::GoReference);
    assert_eq!(pet_swing_multiplier(&reference), 1.0);
    assert!((pet_swing_multiplier(&forever) - 0.8).abs() < 1e-12);
    // Its abilities keep what the reference gives them.
    assert_eq!(
        pet_ability_multipliers(&forever),
        pet_ability_multipliers(&reference)
    );
}

#[test]
fn a_warlocks_demon_swings_for_a_fifth_less() {
    let mut request = fixture("fixtures/forever-gaps/demonology-warlock-pet-values.request.json");
    // The Felhunter: the Imp casts Firebolt and has no swing.
    player(&mut request)["warlock"]["options"]["classOptions"]["summon"] = json!("Felhunter");
    let forever = prepared(&request, Rules::Forever);
    let reference = prepared(&request, Rules::GoReference);
    assert_eq!(pet_swing_multiplier(&reference), 1.0);
    assert!((pet_swing_multiplier(&forever) - 0.8).abs() < 1e-12);
}

// ---------------------------------------------------------------------------------------------
// Iceblade Hacker, Warblade of Caer Darrow and Dreadfrost Saber.
// ---------------------------------------------------------------------------------------------

/// The Protection Warrior of 5 December casting Sunder Armor alone, with no Windfury Totem, with
/// this main hand.
fn sunder_only_with(main_hand: i64) -> Value {
    let mut request =
        fixture("fixtures/forever-gaps/protection-warrior-sunder-20261205.request.json");
    request["raid"]["parties"][0]["buffs"]
        .as_object_mut()
        .unwrap()
        .remove("windfuryTotem");
    let line = json!({"action": {"castSpell": {"spellId": {"spellId": SUNDER, "rank": 5}}}});
    player(&mut request)["rotation"] = json!({"type": "TypeAPL", "priorityList": [line]});
    player(&mut request)["equipment"]["items"][14] = json!({"id": main_hand});
    request
}

fn action<'a>(result: &'a Value, id: &Value) -> Option<&'a Value> {
    result["raidMetrics"]["parties"][0]["players"][0]["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|action| &action["id"] == id)
}

fn total(action: Option<&Value>, field: &str) -> f64 {
    action.map_or(0.0, |action| {
        action["targets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|target| target[field].as_f64().unwrap_or(0.0))
            .sum()
    })
}

fn landed(action: Option<&Value>) -> f64 {
    total(action, "casts")
        - total(action, "misses")
        - total(action, "dodges")
        - total(action, "parries")
}

/// Both weapons' frost hit has a chance of 1 on a landed main hand hit: it follows every swing
/// and no Sunder Armor.
#[test]
fn a_sunder_armor_rolls_no_frost_hit() {
    for (weapon, hit) in [
        (ICEBLADE_HACKER, ICEBLADE_HIT),
        (WARBLADE_OF_CAER_DARROW, WARBLADE_HIT),
    ] {
        let result = simulate(&prepared(&sunder_only_with(weapon), Rules::Forever));
        let autos = landed(action(
            &result,
            &json!({"otherId": "OtherActionAttack", "tag": 1}),
        ));
        let sunders = landed(action(&result, &json!({"spellId": SUNDER})));
        let frost_hit = action(&result, &json!({"spellId": hit}));
        let frost = total(frost_hit, "hits") + total(frost_hit, "crits");
        assert!(sunders > 0.0 && autos > 0.0);
        assert_eq!(
            frost, autos,
            "{weapon}: {autos} autos and {sunders} Sunder Armor"
        );
    }
}

/// Dreadfrost Saber's frost hit hears damage only, as it did before the hotfix.
#[test]
fn dreadfrost_saber_needs_damage() {
    let forever = prepared(&sunder_only_with(DREADFROST_SABER), Rules::Forever);
    let saber = forever["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| {
            effect["kind"] == "spell_data_damage_proc"
                && effect["trigger_aura"] == "Dreadfrost Saber"
        })
        .expect("Dreadfrost Saber's proc");
    assert_eq!(saber["require_damage"], true, "{saber}");
}

// ---------------------------------------------------------------------------------------------
// Revelation with Holy Shock and Light's Vigil.
// ---------------------------------------------------------------------------------------------

/// The Holy Paladin healer reference (Holy Shock 4/4 ranks and Light's Vigil talented) with
/// Revelation on its main hand.
fn holy_paladin_with_revelation() -> Value {
    let mut request = fixture("fixtures/healers/holy-paladin.request.json");
    player(&mut request)["equipment"]["items"][14]["enchant"] = json!(REVELATION_ENCHANT);
    request
}

#[test]
fn revelation_reaches_every_holy_shock_rank_and_lights_vigil() {
    let forever = prepared(&holy_paladin_with_revelation(), Rules::Forever);
    let revelation = effect(&forever, "revelation");
    let affected = list(revelation, "affected_spells");
    let consuming = list(revelation, "consuming_spells");
    // Every Holy Shock rank's strike and heal takes the crit and spends it.
    for id in HOLY_SHOCK.iter().chain(&HOLY_SHOCK_HEALS) {
        let found = positions(&forever, *id);
        assert!(!found.is_empty(), "no spell {id}");
        for position in found {
            assert!(
                affected.contains(&position),
                "Holy Shock {id} is not affected"
            );
            assert!(
                consuming.contains(&position),
                "Holy Shock {id} does not spend it"
            );
        }
    }
    // Light's Vigil's casts and party heals take it and leave it.
    for id in &LIGHTS_VIGIL {
        let found = positions(&forever, *id);
        assert!(!found.is_empty(), "no spell {id}");
        for position in found {
            assert!(
                affected.contains(&position),
                "Light's Vigil {id} is not affected"
            );
            assert!(
                !consuming.contains(&position),
                "Light's Vigil {id} spends it"
            );
        }
    }
    // The fight runs with it.
    let result = simulate(&forever);
    assert!(result["iterationsDone"].as_f64().unwrap() > 0.0);
}

// ---------------------------------------------------------------------------------------------
// Touch of the Grave.
// ---------------------------------------------------------------------------------------------

#[test]
fn touch_of_the_grave_drains_four_percent_and_heals_a_quarter_more() {
    let mut request =
        fixture("fixtures/forever-gaps/protection-warrior-sunder-20261205.request.json");
    player(&mut request)["race"] = json!("RaceUndead");
    let forever = prepared(&request, Rules::Forever);
    let drain = effect(&forever, "touch_of_the_grave");
    assert_eq!(drain["health_fraction"], 0.04);
    assert_eq!(drain["heal_multiplier"], 1.25);
    // The reference prepares no Forever item: its own production Protection Warrior, Undead.
    let mut request =
        fixture("fixtures/mage/prepared-v2/production-protection-warrior.request.json");
    player(&mut request)["race"] = json!("RaceUndead");
    let reference = prepared(&request, Rules::GoReference);
    let drain = effect(&reference, "touch_of_the_grave");
    assert_eq!(drain["health_fraction"], 0.05);
    assert!(drain.get("heal_multiplier").is_none());
    // The fight runs with it.
    let result = simulate(&forever);
    assert!(result["raidMetrics"]["dps"]["avg"].as_f64().unwrap() > 0.0);
}
