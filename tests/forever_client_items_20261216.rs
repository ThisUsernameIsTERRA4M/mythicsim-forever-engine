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

/// The ratings and armor no talent or buff of the fixture scales (Agility adds armor of its own, so
/// the armor is read on the one piece without Agility).
#[test]
fn the_revealed_raid_drops_carry_their_tooltip_stats() {
    let beast = "MobTypeBeast";
    adds(BACK, 278_259, beast, &[("MeleeHitRating", 0.0)]);
    adds(NECK, 278_298, beast, &[("MeleeHitRating", 10.0)]);
    adds(FEET, 278_456, beast, &[("Armor", 144.0)]);
    adds(FEET, 278_480, beast, &[("MeleeCritRating", 14.0)]);
    adds(HEAD, 278_936, beast, &[("DefenseRating", 10.0)]);
    adds(LEGS, 279_488, beast, &[("MeleeHitRating", 10.0)]);
}

/// The spell damage a piece adds against one creature type, if any.
fn versus(item: i32, aura: &str, target: &str) -> Option<f64> {
    prepare(TRINKET, item, target)["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "mob_type_bonus" && effect["aura"] == aura)
        .map(|effect| effect["spell_damage"].as_f64().unwrap())
}

/// Old Gloomlurker Eye: 35 spell damage against Elementals; its use only detects stealth.
#[test]
fn the_gloomlurker_eye_counts_against_elementals_only() {
    let aura = "Old Gloomlurker Eye";
    assert_eq!(versus(278_419, aura, "MobTypeElemental"), Some(35.0));
    assert_eq!(versus(278_419, aura, "MobTypeBeast"), None);
}

/// Wild God's Blessing: 53 spell damage against Beasts and nothing against Undead.
#[test]
fn the_wild_gods_blessing_counts_against_beasts_only() {
    let aura = "Wild God's Blessing";
    assert_eq!(versus(291_869, aura, "MobTypeBeast"), Some(53.0));
    assert_eq!(versus(291_869, aura, "MobTypeUndead"), None);
}

/// The Barrow Deeps' last drops, listed since 16 December 2026: the ratings and haste their
/// tooltips state, for pieces an Elemental Shaman can wear.
#[test]
fn the_last_barrow_deeps_drops_carry_their_tooltip_stats() {
    const FINGER: usize = 10;
    let beast = "MobTypeBeast";
    adds(FINGER, 278_945, beast, &[("ExpertiseRating", 9.0)]);
    adds(FINGER, 278_981, beast, &[("MeleeHitRating", 12.0), ("SpellPenetration", 3.0)]);
    adds(FINGER, 279_499, beast, &[("ArcaneDamage", 37.0)]);
    adds(NECK, 278_980, beast, &[("MeleeHitRating", 16.0)]);
    adds(NECK, 279_498, beast, &[("MeleeCritRating", 21.0), ("ExpertiseRating", 10.0)]);
}

/// Every one of the twenty is an item the engine takes. Riftbite's and Buriza-Do Kyanon's chances
/// on hit and Idol of Primal Attraction's longer Rake state no rate, so they are worn without them.
#[test]
fn the_last_barrow_deeps_drops_are_not_refused() {
    let slots = [
        (4, &[278_964][..]),
        (6, &[278_943, 278_978]),
        (7, &[278_941, 278_971, 279_503]),
        (FEET, &[278_937, 278_966]),
        (TRINKET, &[278_975]),
        (14, &[269_027, 278_665, 278_670, 278_671]),
        (16, &[278_957, 278_969]),
    ];
    for (slot, items) in slots {
        for item in items {
            prepare(slot, *item, "MobTypeDemon");
        }
    }
}
