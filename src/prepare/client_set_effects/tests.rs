//! The 5 piece bonuses of the Tier 1 class sets (ItemSets 2098 to 2115), which no request can reach:
//! an item goes to the slot its type names, so only four crafted pieces of a set can be worn. The
//! tests count extra pieces beside the equipment (`item_sets::EXTRA_PIECES`) and read the
//! prepared input a class gets with five pieces against four. The 2, 3 and 4 piece bonuses are
//! checked end to end in `tests/forever_tier1_sets_20261113.rs`.

use serde_json::{json, Value};

use crate::prepare::item_sets::EXTRA_PIECES;
use crate::Rules;

#[path = "../../../tests/support/rogue_113483.rs"]
mod rogue_113483;
#[path = "../../../tests/support/shaman_layout.rs"]
mod shaman_layout;
#[path = "../../../tests/support/warrior_trees_20261104.rs"]
mod warrior_trees_20261104;

/// The live Feral board's talents in client 1.60.1.70707's order, which include Shifting Power.
const FERAL_TALENTS: &str = "050022-55000032023012125001-055";

struct Case {
    set: &'static str,
    id: i32,
    fixture: &'static str,
}

const MAGE: Case = Case {
    set: "Manaflare Regalia",
    id: 2098,
    fixture: "fixtures/dev-notes-20261102/arcane-mage.request.json",
};
const ROGUE: Case = Case {
    set: "Grimstitch Armor",
    id: 2099,
    fixture: "fixtures/forever-gaps/combat-rogue-darkmantle-riposte.request.json",
};
const WARLOCK: Case = Case {
    set: "Demonheart Raiment",
    id: 2100,
    fixture: "fixtures/forever-gaps/demonology-warlock-mob-type-bonus.request.json",
};
const HUNTER: Case = Case {
    set: "Wildstalker Armor",
    id: 2101,
    fixture: "fixtures/forever-gaps/marksmanship-hunter-sequence-conditions.request.json",
};
const ARMS: Case = Case {
    set: "Battlegear of Glory",
    id: 2102,
    fixture: "fixtures/forever-gaps/arms-warrior-revenge.request.json",
};
const PROTECTION: Case = Case {
    set: "Battleplate of Glory",
    id: 2103,
    fixture: "fixtures/forever-gaps/protection-warrior-shield-bash.request.json",
};
const SHADOW: Case = Case {
    set: "Raiments of Conviction",
    id: 2105,
    fixture: "fixtures/forever-gaps/shadow-priest-chastise.request.json",
};
const ENHANCEMENT: Case = Case {
    set: "The Spiritcaller's Rage",
    id: 2110,
    fixture: "fixtures/forever-gaps/enhancement-shaman-beaststalker-armor.request.json",
};
const ELEMENTAL: Case = Case {
    set: "The Spiritcaller's Storm",
    id: 2111,
    fixture: "fixtures/forever-gaps/elemental-shaman-the-elements.request.json",
};
const GUARDIAN: Case = Case {
    set: "Grovekeeper Rage",
    id: 2113,
    fixture: "fixtures/forever-gaps/feral-bear-druid-thorns.request.json",
};
const BALANCE: Case = Case {
    set: "Grovekeeper Eclipse",
    id: 2114,
    fixture: "fixtures/forever-gaps/balance-druid-thorns.request.json",
};
const FERAL: Case = Case {
    set: "Grovekeeper Ferocity",
    id: 2115,
    fixture: "fixtures/mage/prepared-v2/production-feral-druid.request.json",
};

fn request(case: &Case, talents: Option<&str>) -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(case.fixture);
    let mut request: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    rogue_113483::forever_request(&mut request);
    warrior_trees_20261104::forever_request(&mut request);
    shaman_layout::forever_request(&mut request);
    let player = &mut request["raid"]["parties"][0]["players"][0];
    match case.id {
        2113 => player["talentsString"] = json!("-5500033212310212551-055"),
        2115 => player["talentsString"] = json!(FERAL_TALENTS),
        _ => {}
    }
    if let Some(talents) = talents {
        player["talentsString"] = json!(talents);
    }
    request["simOptions"]["iterations"] = json!(5);
    request
}

/// The set's bonuses reached by this many pieces, counted beside the equipment, which holds none
/// of them.
fn with_pieces(case: &Case, pieces: usize) -> Result<Value, String> {
    with_pieces_and_talents(case, pieces, None)
}

/// As [`with_pieces`], with the request's talents replaced.
fn with_pieces_and_talents(
    case: &Case,
    pieces: usize,
    talents: Option<&str>,
) -> Result<Value, String> {
    EXTRA_PIECES.with(|extra| {
        *extra.borrow_mut() = (0..pieces)
            .map(|_| (case.id, case.set.to_string(), 0))
            .collect();
    });
    let result = crate::prepare_json_with(
        request(case, talents).to_string().as_bytes(),
        "rust",
        Rules::Forever,
    )
    .map_err(|err| err.to_string());
    EXTRA_PIECES.with(|extra| extra.borrow_mut().clear());
    result
}

fn spell<'a>(prepared: &'a Value, class_spell: &str) -> &'a Value {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|spell| spell["class_spell"] == class_spell)
        .unwrap_or_else(|| panic!("no spell named {class_spell}"))
}

/// A spell's cooldown in seconds with four pieces and with five.
fn cooldowns(case: &Case, class_spell: &str) -> (f64, f64) {
    let read = |pieces| {
        let prepared = with_pieces(case, pieces).unwrap_or_else(|err| panic!("{err}"));
        spell(&prepared, class_spell)["cd"]["duration_ns"]
            .as_f64()
            .unwrap()
            / 1e9
    };
    (read(4), read(5))
}

#[test]
fn the_rogues_five_piece_takes_five_energy_off_eviscerate() {
    let cost = |pieces| {
        let prepared = with_pieces(&ROGUE, pieces).unwrap();
        let spell = spell(&prepared, "eviscerate");
        (
            spell["cost"]["flat_modifier"].as_i64().unwrap(),
            spell["default_cast"]["cost"].as_f64().unwrap(),
        )
    };
    let (before, after) = (cost(4), cost(5));
    assert_eq!(after.0, before.0 - 5, "{before:?} then {after:?}");
}

#[test]
fn the_hunters_five_piece_takes_a_second_off_aimed_shot_and_multi_shot() {
    for class_spell in ["aimed_shot", "multi_shot"] {
        let (before, after) = cooldowns(&HUNTER, class_spell);
        assert_eq!(before, 6.0, "{class_spell}");
        assert_eq!(after, 5.0, "{class_spell}");
    }
}

/// A spell's cooldown in seconds with four pieces and with five, found by its spell ID: Bloodrage
/// and Barkskin carry no class spell name.
fn cooldowns_by_id(case: &Case, spell_id: i64) -> (f64, f64) {
    let read = |pieces| {
        let prepared = with_pieces(case, pieces).unwrap_or_else(|err| panic!("{err}"));
        prepared["player"]["spells"]
            .as_array()
            .unwrap()
            .iter()
            .find(|spell| spell["action_id"]["spell_id"] == spell_id)
            .unwrap_or_else(|| panic!("no spell {spell_id}"))["cd"]["duration_ns"]
            .as_f64()
            .unwrap()
            / 1e9
    };
    (read(4), read(5))
}

/// Hotfix push 114670: the Arms and Fury 5 piece takes 30 sec off Bloodrage, and the Protection 5
/// piece 60 sec off Last Stand.
#[test]
fn the_warriors_five_pieces_shorten_bloodrage_and_last_stand() {
    assert_eq!(cooldowns_by_id(&ARMS, 2687), (60.0, 30.0));
    // Last Stand's own cooldown is the row's less the talents' mods, so only the difference is
    // the bonus's.
    let (before, after) = cooldowns(&PROTECTION, "last_stand");
    assert!(before > 60.0, "{before}");
    assert_eq!(after, before - 60.0);
    // Recklessness keeps its cooldown.
    let (before, after) = cooldowns(&ARMS, "recklessness");
    assert_eq!(before, after);
}

/// Hotfix push 114670: the Elemental 5 piece takes 30 sec off Lightning Mastery.
#[test]
fn the_shamans_five_pieces_shorten_stormstrike_and_lightning_mastery() {
    assert_eq!(cooldowns(&ENHANCEMENT, "stormstrike_cast"), (8.0, 7.5));
    let (before, after) = cooldowns(&ELEMENTAL, "elemental_mastery");
    assert_eq!(after, before - 30.0, "{before}");
}

/// Hotfix push 114670: the Guardian 5 piece takes 20 sec off Barkskin.
#[test]
fn the_guardians_five_piece_takes_twenty_seconds_off_barkskin() {
    assert_eq!(cooldowns_by_id(&GUARDIAN, 22812), (60.0, 40.0));
}

#[test]
fn the_ferals_five_piece_takes_a_second_off_shifting_power() {
    // Hotfix push 113531 halves the cooldown to 8 seconds under Forever's rules.
    assert_eq!(cooldowns(&FERAL, "shifting_power"), (8.0, 7.0));
}

#[test]
fn the_balance_five_piece_lengthens_insect_swarm_by_three_seconds() {
    let flat = |pieces| {
        let prepared = with_pieces(&BALANCE, pieces).unwrap();
        spell(&prepared, "insect_swarm")["dot"]["base_duration_flat_ns"]
            .as_f64()
            .unwrap()
            / 1e9
    };
    assert_eq!(flat(5) - flat(4), 3.0);
}

/// The effect of a kind in a prepared export.
fn effect<'a>(prepared: &'a Value, kind: &str) -> Option<&'a Value> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == kind)
}

#[test]
fn the_warlocks_five_piece_raises_life_tap_mana_alone() {
    let tap = |pieces| {
        let prepared = with_pieces(&WARLOCK, pieces).unwrap();
        effect(&prepared, "life_tap").unwrap().clone()
    };
    let (before, after) = (tap(4), tap(5));
    // The health side (base amount, Improved Life Tap's multiplier) is untouched, and the field
    // is absent without the bonus.
    assert!(before.get("mana_bonus").is_none(), "{before}");
    assert_eq!(after["mana_bonus"], json!(0.2));
    assert_eq!(after["base_amount"], before["base_amount"]);
    assert_eq!(after["mana_multiplier"], before["mana_multiplier"]);
}

/// Forever's rules read the Mage tree in the client's order: Missile Barrage is the seventh
/// Arcane talent, Combustion the seventeenth Fire talent and Fingers of Frost the sixteenth
/// Frost talent.
const MAGE_ALL_THREE: &str = "0000002-00000000000000001-0000000000000002";
const MAGE_MISSILE_BARRAGE_ALONE: &str = "0000002-0-0";
const MAGE_COMBUSTION_ALONE: &str = "0-00000000000000001-0";
const MAGE_FINGERS_ALONE: &str = "0-0-0000000000000002";

/// Hotfix push 114670: five points on Fingers of Frost's chance and a fourth Combustion crit,
/// with Missile Barrage left as it was (the bonus no longer names Frostfire Bolt).
#[test]
fn the_mages_five_piece_adds_fingers_of_frost_chance_and_a_combustion_crit() {
    let five = with_pieces_and_talents(&MAGE, 5, Some(MAGE_ALL_THREE)).unwrap();
    let four = with_pieces_and_talents(&MAGE, 4, Some(MAGE_ALL_THREE)).unwrap();
    let field =
        |prepared: &Value, kind: &str, name: &str| effect(prepared, kind).unwrap()[name].clone();
    let chance = |prepared: &Value| {
        field(prepared, "fingers_of_frost", "proc_chance")
            .as_f64()
            .unwrap()
    };
    assert!((chance(&five) - chance(&four) - 0.05).abs() < 1e-12);
    assert_eq!(field(&four, "combustion", "max_crits"), json!(3));
    assert_eq!(field(&five, "combustion", "max_crits"), json!(4));
    assert_eq!(
        effect(&five, "missile_barrage"),
        effect(&four, "missile_barrage")
    );
}

/// A part whose talent is not taken does nothing, and the request is not refused.
#[test]
fn the_mages_five_piece_does_nothing_for_a_talent_not_taken() {
    for (talents, kind) in [
        (MAGE_MISSILE_BARRAGE_ALONE, "missile_barrage"),
        (MAGE_FINGERS_ALONE, "fingers_of_frost"),
        (MAGE_COMBUSTION_ALONE, "combustion"),
    ] {
        let prepared = with_pieces_and_talents(&MAGE, 5, Some(talents)).unwrap();
        for other in ["missile_barrage", "fingers_of_frost", "combustion"] {
            assert_eq!(
                effect(&prepared, other).is_some(),
                other == kind,
                "{talents}"
            );
        }
    }
}

/// Hotfix push 114670: Arcane Power's 3 min cooldown is 2 min with five pieces.
#[test]
fn the_mages_five_piece_takes_a_minute_off_arcane_power() {
    let cooldown = |pieces| {
        let prepared = with_pieces(&MAGE, pieces).unwrap();
        prepared["player"]["spells"]
            .as_array()
            .unwrap()
            .iter()
            .find(|spell| spell["action_id"]["spell_id"] == 12042)
            .expect("Arcane Power")["cd"]["duration_ns"]
            .as_f64()
            .unwrap()
            / 1e9
    };
    assert_eq!(cooldown(4), 180.0);
    assert_eq!(cooldown(5), 120.0);
}

#[test]
fn the_priests_five_piece_leaves_devouring_plague_no_cooldown() {
    let cooldown = |pieces| {
        let prepared = with_pieces(&SHADOW, pieces).unwrap();
        let spells = prepared["player"]["spells"].as_array().unwrap();
        let plague: Vec<f64> = spells
            .iter()
            .filter(|spell| spell["class_spell"] == "devouring_plague")
            .map(|spell| spell["cd"]["duration_ns"].as_f64().unwrap() / 1e9)
            .collect();
        assert!(!plague.is_empty());
        plague
    };
    // 24 sec less 60 sec is below zero, which the export floors.
    assert!(cooldown(4).iter().all(|cd| *cd == 24.0));
    assert!(cooldown(5).iter().all(|cd| *cd == 0.0));
}

/// The five piece bonuses that are applied are reached: each set registers its status aura.
#[test]
fn the_prepared_five_piece_bonuses_register_their_aura() {
    for case in [
        &MAGE,
        &ROGUE,
        &WARLOCK,
        &HUNTER,
        &ARMS,
        &PROTECTION,
        &SHADOW,
        &ENHANCEMENT,
        &ELEMENTAL,
        &GUARDIAN,
        &BALANCE,
        &FERAL,
    ] {
        let prepared = with_pieces(case, 5).unwrap_or_else(|err| panic!("{}: {err}", case.set));
        let label = format!("{} 5P", case.set);
        assert!(
            prepared["player"]["auras"]
                .as_array()
                .unwrap()
                .iter()
                .any(|aura| aura["label"] == label),
            "{label}"
        );
    }
}

/// Every client set the classes contribute names all four of its bonuses: each applied, or listed
/// as not prepared.
#[test]
fn every_class_bonus_is_applied_or_named_as_not_prepared() {
    let sets = crate::classes::client_item_sets();
    assert_eq!(sets.len(), 12);
    for client in sets {
        let mut counts: Vec<i32> = client.set.bonuses.iter().map(|(n, _)| *n).collect();
        counts.extend(client.not_prepared);
        counts.sort_unstable();
        assert_eq!(counts, [2, 3, 4, 5], "{}", client.set.name);
    }
}
