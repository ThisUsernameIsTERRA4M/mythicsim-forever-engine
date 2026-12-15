//! The rest of the level 60 item pass of 14 December 2026 ("raid loot modestly improved", live
//! hotfix push 114977): the 286 rows beside the 56 of `forever_raid_items_20261214.rs`, from
//! Wowhead's Forever planner of 15 December. A tooltip that still shows the old item level
//! already shows the new stat lines (Regent's Veil: "Improves your chance to hit by 1.0%" and no
//! health per 5 sec).
//!
//! The tests dress the Elemental Shaman of `fixtures/forever-gaps/elemental-shaman-the-elements`
//! in one piece and read what it adds over the empty slot.
use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};

const BACK: usize = 3;
const HANDS: usize = 6;
const LEGS: usize = 8;

fn prepare(slot: usize, item: i32, target: &str) -> Value {
    let mut request: Value = serde_json::from_str(include_str!(
        "../fixtures/forever-gaps/elemental-shaman-the-elements.request.json"
    ))
    .unwrap();
    let gear = &mut request["raid"]["parties"][0]["players"][0]["equipment"]["items"];
    gear[slot] = json!({ "id": item });
    for enemy in request["encounter"]["targets"].as_array_mut().unwrap() {
        enemy["mobType"] = json!(target);
    }
    prepare_json_with(request.to_string().as_bytes(), "raid", Rules::Forever).unwrap()
}

/// What the piece adds to each stat over the empty slot.
fn adds(slot: usize, item: i32, stats: &[(&str, f64)]) {
    let empty = prepare(slot, 0, "MobTypeBeast");
    let worn = prepare(slot, item, "MobTypeBeast");
    for (stat, expected) in stats {
        let value = |p: &Value| p["player"]["stats"][stat].as_f64().unwrap();
        assert_eq!(
            value(&worn) - value(&empty),
            *expected,
            "item {item} {stat}"
        );
    }
}

/// Regent's Veil at item level 68: 1% hit in place of the 15 health per 5 sec, and 52 armor.
#[test]
fn regents_veil_trades_its_health_regeneration_for_hit() {
    adds(
        BACK,
        278_550,
        &[
            ("MeleeHitRating", 10.0),
            ("DefenseRating", 4.0),
            ("Armor", 52.0),
        ],
    );
    let regen = prepare(BACK, 278_550, "MobTypeBeast")["effects"]
        .as_array()
        .unwrap()
        .iter()
        .any(|effect| effect["aura"] == "Regent's Veil");
    assert!(!regen, "the veil has no effect of its own left");
}

/// Cloak of Wild Majesty at item level 72: 33 healing, 11 spell damage, 55 armor.
#[test]
fn cloak_of_wild_majesty_scales_to_item_level_72() {
    adds(
        BACK,
        280_205,
        &[
            ("HealingPower", 33.0),
            ("SpellDamage", 11.0),
            ("Armor", 55.0),
        ],
    );
}

/// Spiritcaller Leggings since the pass: spell power and crit in place of Agility and expertise.
#[test]
fn spiritcaller_leggings_carry_spell_power_and_crit() {
    adds(
        LEGS,
        273_932,
        &[
            ("HealingPower", 11.0),
            ("SpellDamage", 11.0),
            ("MeleeCritRating", 14.0),
            ("ExpertiseRating", 0.0),
        ],
    );
}

/// Gemcutter's Grips: 33 attack power against Elementals (was 18), none against a Beast.
#[test]
fn gemcutters_grips_grant_33_attack_power_against_elementals() {
    let bonus = |p: &Value| {
        p["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["kind"] == "mob_type_bonus" && e["aura"] == "Gemcutter's Grips")
            .cloned()
    };
    let effect = bonus(&prepare(HANDS, 278_918, "MobTypeElemental")).unwrap();
    assert_eq!(effect["attack_power"], 33.0);
    assert!(bonus(&prepare(HANDS, 278_918, "MobTypeBeast")).is_none());
}
