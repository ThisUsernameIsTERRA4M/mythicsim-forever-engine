//! The client set bonuses of the Premier PvP sets of 16 December 2026 that neither the reference
//! nor a client set module owns, for damage and tank specs (`src/prepare/client_set_rows.rs`).
//! Before 18 December 2026 only healers read them.
//!
//! A bonus is read as the change it makes beyond the pieces' own stats: what the pieces add
//! together, less what each adds alone.

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn read(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

/// The fixture with these (slot, item) pairs, the given slots emptied first.
fn wearing(fixture: &str, slots: &[usize], items: &[(usize, i64)]) -> Value {
    let mut request = read(fixture);
    let equipment = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap();
    equipment.resize(17, json!({}));
    for slot in slots {
        equipment[*slot] = json!({});
    }
    for (slot, id) in items {
        equipment[*slot] = json!({ "id": id });
    }
    request
}

fn prepare(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"))
}

fn stat(prepared: &Value, name: &str) -> f64 {
    prepared["player"]["stats"][name].as_f64().unwrap()
}

fn has_aura(prepared: &Value, label: &str) -> bool {
    prepared["player"]["auras"]
        .as_array()
        .unwrap()
        .iter()
        .any(|aura| aura["label"] == label)
}

/// The highest rank the character has of a spell, by the engine's class spell name.
fn spell<'a>(prepared: &'a Value, class_spell: &str) -> &'a Value {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|spell| spell["class_spell"] == class_spell)
        .max_by_key(|spell| spell["action_id"]["spell_id"].as_i64())
        .unwrap_or_else(|| panic!("no spell named {class_spell}"))
}

fn near(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() < 1e-6
}

const AFFLICTION: &str = "fixtures/forever-gaps/affliction-warlock-soulrip-staff.request.json";
const ENHANCEMENT: &str = "fixtures/forever-gaps/enhancement-shaman-ceremonial-mallet.request.json";

/// Lieutenant Commander's Threads (346): Premier Dreadweave Mantle 272801, Boots 272794, Gloves
/// 272796 and Legguards 272657 in the shoulder, feet, hands and legs slots.
const THREADS: [(usize, i64); 4] = [(2, 272801), (9, 272794), (6, 272796), (8, 272657)];
/// Lieutenant Commander's Earthshaker (2088): Premier Flatmail Shoulders 274181, Greaves 274192,
/// Grips 274177 and Leggings 274180.
const EARTHSHAKER: [(usize, i64); 4] = [(2, 274181), (9, 274192), (6, 274177), (8, 274180)];
const SLOTS: [usize; 4] = [2, 9, 6, 8];

/// What the first `n` pieces add to a stat beyond what each adds alone.
fn bonus(fixture: &str, set: &[(usize, i64)], n: usize, name: &str) -> f64 {
    let with = |items: &[(usize, i64)]| {
        stat(
            &prepare(&wearing(fixture, &SLOTS, items), Rules::Forever),
            name,
        )
    };
    let none = with(&[]);
    let alone: f64 = set[..n].iter().map(|piece| with(&[*piece]) - none).sum();
    with(&set[..n]) - none - alone
}

/// The bug report's pieces (sim 9ea14d0d, 18 December 2026): the Mantle and Boots give the two
/// piece's 23 spell damage and healing (spell 14047) to an Affliction Warlock.
#[test]
fn an_affliction_warlock_wearing_two_threads_pieces_gets_23_spell_damage() {
    assert!(near(bonus(AFFLICTION, &THREADS, 2, "SpellDamage"), 23.0));
    assert!(near(bonus(AFFLICTION, &THREADS, 2, "HealingPower"), 23.0));
    let two = prepare(&wearing(AFFLICTION, &SLOTS, &THREADS[..2]), Rules::Forever);
    assert!(has_aura(&two, "Lieutenant Commander's Threads 2P"));
    assert!(!has_aura(&two, "Lieutenant Commander's Threads 4P"));
}

/// The reference counts the pieces for nothing, as in Go.
#[test]
fn the_reference_rules_count_the_threads_for_nothing() {
    // Slot 14's cloak is a client item the reference does not hold.
    let mut request = wearing(AFFLICTION, &SLOTS, &THREADS[..2]);
    request["raid"]["parties"][0]["players"][0]["equipment"]["items"][14] = json!({});
    let two = prepare(&request, Rules::GoReference);
    assert!(!has_aura(&two, "Lieutenant Commander's Threads 2P"));
}

/// The four piece (spell 23047) takes 0.2 sec off Immolate's cast and its global cooldown.
#[test]
fn four_threads_pieces_cut_immolates_cast_and_global_cooldown() {
    let three = prepare(&wearing(AFFLICTION, &SLOTS, &THREADS[..3]), Rules::Forever);
    let four = prepare(&wearing(AFFLICTION, &SLOTS, &THREADS), Rules::Forever);
    assert!(has_aura(&four, "Lieutenant Commander's Threads 4P"));
    let cast = |prepared: &Value, field: &str| {
        spell(prepared, "immolate")["default_cast"][field]
            .as_i64()
            .unwrap()
    };
    assert_eq!(
        cast(&three, "cast_time_ns") - cast(&four, "cast_time_ns"),
        200_000_000
    );
    assert_eq!(cast(&three, "gcd_ns") - cast(&four, "gcd_ns"), 200_000_000);
    // Shadow Bolt keeps its cast.
    assert_eq!(
        spell(&three, "shadow_bolt")["default_cast"]["cast_time_ns"],
        spell(&four, "shadow_bolt")["default_cast"]["cast_time_ns"]
    );
}

/// A melee Premier set: the Earthshaker's two piece is 40 melee and ranged attack power (spell
/// 14049) for an Enhancement Shaman, and its four piece 2% crit on the Shocks (spell 22804). The
/// fixture's melee attack power multipliers scale the 40 to 41; ranged attack power shows it as is.
#[test]
fn an_enhancement_shaman_gets_the_earthshaker_bonuses() {
    assert!(near(
        bonus(ENHANCEMENT, &EARTHSHAKER, 2, "RangedAttackPower"),
        40.0
    ));
    assert!(near(
        bonus(ENHANCEMENT, &EARTHSHAKER, 2, "AttackPower"),
        41.0
    ));
    let three = prepare(
        &wearing(ENHANCEMENT, &SLOTS, &EARTHSHAKER[..3]),
        Rules::Forever,
    );
    let four = prepare(&wearing(ENHANCEMENT, &SLOTS, &EARTHSHAKER), Rules::Forever);
    assert!(has_aura(&four, "Lieutenant Commander's Earthshaker 4P"));
    let crit = |prepared: &Value, name: &str| {
        spell(prepared, name)["bonus_crit_percent"]
            .as_f64()
            .unwrap()
    };
    for shock in ["earth_shock", "flame_shock_direct", "frost_shock"] {
        assert!(
            near(crit(&four, shock) - crit(&three, shock), 2.0),
            "{shock}"
        );
    }
    assert!(near(
        crit(&four, "lightning_bolt"),
        crit(&three, "lightning_bolt")
    ));
}

/// Champion's Wildhide (2080): Premier Wyrmhide Shoulders 273387, Treads 273383, Gauntlets 273382
/// and Leggings 273385. Its four piece (spell 23218) is 15% movement speed in the feral forms, a
/// passive speed that does not stack with another: Bear Form gains it, and Cat Form keeps its own
/// 25%.
#[test]
fn four_wildhide_pieces_speed_bear_form() {
    const FERAL: &str = "fixtures/forever-gaps/feral-druid-defias-leather.request.json";
    let set = [(2, 273387), (9, 273383), (6, 273382), (8, 273385)];
    let speeds = |prepared: &Value, form: &str| -> Vec<f64> {
        let aura = prepared["player"]["auras"]
            .as_array()
            .unwrap()
            .iter()
            .find(|aura| aura["label"] == form)
            .unwrap_or_else(|| panic!("no {form}"));
        aura["exclusive_memberships"]
            .as_array()
            .map(|all| {
                all.iter()
                    .filter(|m| m["category"] == "PassiveMovementSpeed")
                    .map(|m| m["priority"].as_f64().unwrap())
                    .collect()
            })
            .unwrap_or_default()
    };
    let three = prepare(&wearing(FERAL, &SLOTS, &set[..3]), Rules::Forever);
    let four = prepare(&wearing(FERAL, &SLOTS, &set), Rules::Forever);
    assert!(has_aura(&four, "Champion's Wildhide 4P"));
    assert!(speeds(&three, "Bear Form").is_empty());
    assert_eq!(speeds(&four, "Bear Form"), [0.15]);
    assert_eq!(speeds(&three, "Cat Form"), [0.25]);
    assert_eq!(speeds(&four, "Cat Form"), [0.25]);
}

/// A piece counts toward its own set ID only. Premier Warlord's Magus Raiment 272500 and
/// Centurion's Magus Boots 272504 are two pieces of Warlord's Regalia (387), whose two piece is 20
/// Stamina (spell 14467). Season of Discovery's General's Silk Boots 231597 carry the same set name
/// under set 1727 and reach nothing with the Raiment.
#[test]
fn a_set_name_shared_by_another_set_id_is_not_a_second_piece() {
    const ARCANE: &str = "fixtures/dev-notes-20261102/arcane-mage.request.json";
    let stamina = |chest: i64, feet: i64| {
        let items: Vec<(usize, i64)> = [(4, chest), (9, feet)]
            .into_iter()
            .filter(|(_, id)| *id != 0)
            .collect();
        // No buffs or talents, so no Stamina multiplier scales the bonus.
        let mut request = wearing(ARCANE, &[4, 9], &items);
        let player = &mut request["raid"]["parties"][0]["players"][0];
        player["buffs"] = json!({});
        player["talentsString"] = json!("");
        stat(&prepare(&request, Rules::Forever), "Stamina")
    };
    let pair =
        |chest, feet| stamina(chest, feet) - stamina(chest, 0) - stamina(0, feet) + stamina(0, 0);
    assert_eq!(pair(272_500, 272_504), 20.0);
    assert_eq!(pair(272_500, 231_597), 0.0);
}
