//! The Argent Dawn trinkets, from their Wowhead Forever tooltips of 3 December 2026
//! (`tools/rust_live_items.py`, bonus rows in `data/forever-live-item-bonuses.jsonl`):
//!
//! - Seal of the Dawn (13209): "Equip: +78 Attack Power against Undead." Its row holds no stat,
//!   so before the bonus row it simmed as an empty trinket: a Combat Rogue's player report (3
//!   December 2026) had it below Behemoth Bones' 34 attack power against an Undead boss.
//! - Rune of the Dawn (19812): "Equip: Increases damage done to Undead by magical spells and
//!   effects by up to 46."
//!
//! Both lines end "Allows the acquisition of Scourgestones on behalf of the Argent Dawn.", which
//! the tool now reads past.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const SEAL_OF_THE_DAWN: i64 = 13209;
const RUNE_OF_THE_DAWN: i64 = 19812;
const TRINKET: usize = 13;

fn fixture(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(20);
    request
}

fn player(request: &mut Value) -> &mut Value {
    &mut request["raid"]["parties"][0]["players"][0]
}

/// A request from this fixture wearing this trinket in its second trinket slot (0 for none),
/// against targets of this creature type (None for the fixture's).
fn wearing(path: &str, trinket: i64, mob_type: Option<&str>) -> Value {
    let mut request = fixture(path);
    if path == PALADIN {
        player(&mut request)["talentsString"] = json!("");
    }
    player(&mut request)["equipment"]["items"][TRINKET] = if trinket == 0 {
        json!({})
    } else {
        json!({ "id": trinket })
    };
    if let Some(mob_type) = mob_type {
        for target in request["encounter"]["targets"].as_array_mut().unwrap() {
            target["mobType"] = json!(mob_type);
        }
    }
    request
}

const HUNTER: &str = "fixtures/forever-gaps/marksmanship-hunter-sequence-conditions.request.json";
const PALADIN: &str = "fixtures/mage/prepared-v2/holy-paladin-healing.request.json";

fn prepared(request: &Value) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err}"))
}

/// The `mob_type_bonus` effect of an item's aura, if the prepared input has one.
fn bonus<'a>(prepared: &'a Value, aura: &str) -> Option<&'a Value> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "mob_type_bonus" && effect["aura"] == aura)
}

fn dps(value: &Value) -> f64 {
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    result["raidMetrics"]["parties"][0]["players"][0]["dps"]["avg"]
        .as_f64()
        .unwrap()
}

/// Against Undead the seal adds 78 attack power, melee and ranged; against any other type, or
/// none, nothing.
#[test]
fn the_seal_of_the_dawn_adds_attack_power_against_undead_alone() {
    let undead = prepared(&wearing(HUNTER, SEAL_OF_THE_DAWN, Some("MobTypeUndead")));
    let effect = bonus(&undead, "Seal of the Dawn").expect("the bonus against Undead");
    assert_eq!(effect["attack_power"], 78.0);
    assert_eq!(effect["ranged_attack_power"], 78.0);
    assert_eq!(effect["spell_damage"], 0.0);
    for mob_type in [None, Some("MobTypeDemon"), Some("MobTypeHumanoid")] {
        let other = prepared(&wearing(HUNTER, SEAL_OF_THE_DAWN, mob_type));
        assert!(bonus(&other, "Seal of the Dawn").is_none(), "{mob_type:?}");
    }
}

/// The same request deals more damage with the seal than with an empty slot against Undead, and
/// the same without a creature type.
#[test]
fn the_seal_of_the_dawn_raises_damage_against_undead() {
    let undead_seal = dps(&prepared(&wearing(
        HUNTER,
        SEAL_OF_THE_DAWN,
        Some("MobTypeUndead"),
    )));
    let undead_empty = dps(&prepared(&wearing(HUNTER, 0, Some("MobTypeUndead"))));
    assert!(
        undead_seal - undead_empty > 3.0,
        "seal {undead_seal}, empty {undead_empty}"
    );
    let none_seal = dps(&prepared(&wearing(HUNTER, SEAL_OF_THE_DAWN, None)));
    let none_empty = dps(&prepared(&wearing(HUNTER, 0, None)));
    assert_eq!(none_seal, none_empty);
}

/// Against Undead the rune adds 46 spell damage; against any other type, nothing.
#[test]
fn the_rune_of_the_dawn_adds_spell_damage_against_undead_alone() {
    let undead = prepared(&wearing(PALADIN, RUNE_OF_THE_DAWN, Some("MobTypeUndead")));
    let effect = bonus(&undead, "Rune of the Dawn").expect("the bonus against Undead");
    assert_eq!(effect["spell_damage"], 46.0);
    assert_eq!(effect["attack_power"].as_f64().unwrap_or(0.0), 0.0);
    dps(&undead);
    let other = prepared(&wearing(PALADIN, RUNE_OF_THE_DAWN, Some("MobTypeBeast")));
    assert!(bonus(&other, "Rune of the Dawn").is_none());
}
