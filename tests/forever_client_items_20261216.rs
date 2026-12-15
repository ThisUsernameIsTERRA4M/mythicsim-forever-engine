//! Raid drops whose Forever tooltips Wowhead reveals since 16 December 2026, from the live rows of
//! hotfix push 114977 (Hyjal Summit and the Barrow Deeps). The app refused players who wore three
//! of them: Phantom Commander Cloak, Skywarden Pendant and Mask of the Dreadmother.
//!
//! The tests dress the Elemental Shaman of `fixtures/forever-gaps/elemental-shaman-the-elements`
//! in one piece and read what it adds over the empty slot.
use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};

const HEAD: usize = 0;
const NECK: usize = 1;
const BACK: usize = 3;
const LEGS: usize = 8;
const FEET: usize = 9;
const TRINKET: usize = 12;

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

/// What the piece adds to each stat over the empty slot, against one creature type.
fn adds(slot: usize, item: i32, target: &str, stats: &[(&str, f64)]) {
    let empty = prepare(slot, 0, target);
    let worn = prepare(slot, item, target);
    for (stat, expected) in stats {
        let value = |p: &Value| p["player"]["stats"][stat].as_f64().unwrap_or(0.0);
        let got = value(&worn) - value(&empty);
        assert!((got - expected).abs() < 1e-9, "item {item} {stat}: {got}");
    }
}

#[test]
fn the_revealed_raid_drops_carry_their_tooltip_stats() {
    let beast = "MobTypeBeast";
    adds(BACK, 278_259, beast, &[("Armor", 52.0)]);
    adds(NECK, 278_298, beast, &[("MeleeHitRating", 10.0)]);
    adds(FEET, 278_456, beast, &[("Armor", 144.0)]);
    adds(FEET, 278_480, beast, &[("Armor", 141.0)]);
    adds(
        HEAD,
        278_936,
        beast,
        &[("DefenseRating", 10.0), ("Armor", 167.0)],
    );
    adds(
        LEGS,
        279_488,
        beast,
        &[("MeleeHitRating", 10.0), ("Armor", 184.0)],
    );
}

/// Old Gloomlurker Eye: 35 spell damage against Elementals; its use only detects stealth.
#[test]
fn the_gloomlurker_eye_counts_against_elementals_only() {
    adds(
        TRINKET,
        278_419,
        "MobTypeElemental",
        &[("SpellDamage", 35.0)],
    );
    adds(TRINKET, 278_419, "MobTypeBeast", &[("SpellDamage", 0.0)]);
}

/// Wild God's Blessing gives 53 spell damage against Beasts and nothing against Undead.
#[test]
fn the_wild_gods_blessing_counts_against_beasts_only() {
    adds(TRINKET, 291_869, "MobTypeBeast", &[("SpellDamage", 53.0)]);
    adds(TRINKET, 291_869, "MobTypeUndead", &[("SpellDamage", 0.0)]);
}
