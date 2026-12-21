//! Seal of Righteousness's and Seal of Fury's damage on hit roll every weapon proc, as a swing
//! does, under both rules since 21 December 2026 (`seals::seal_damage_flags`). From 5 to 20
//! December Forever's rules gave the seal hits Suppress Weapon Procs. Public raid logs show them
//! rolling Crusader, Fiery Weapon, Frost Oil, Shadow Oil and Hexcalibur's chance on hit at about
//! a swing's chance (the evidence is on `seal_damage_flags`). The hits stay procs, so Windfury
//! Totem, which hears no passive spell that names no main hand, still skips them.

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

/// A Retribution Paladin on Seal of Righteousness, Hexcalibur in the main hand, Shadow Oil on it.
const PALADIN: &str = "fixtures/forever-gaps/retribution-paladin-venomclasp-gauntlets.request.json";
const HEXCALIBUR: i64 = 278661;
const CRUSADER: i64 = 1900;
const FIERY_WEAPON: i64 = 803;
const FROST_OIL: i64 = 3595;
const SEAL_HITS: [&str; 2] = ["seal_of_righteousness_proc", "seal_of_fury_proc"];

fn request() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(PALADIN);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(3);
    request
}

/// The request with the main hand's permanent enchant or the oil on it changed.
fn wearing(enchant: Option<i64>, imbue: Option<i64>) -> Value {
    let mut request = request();
    let player = &mut request["raid"]["parties"][0]["players"][0];
    if let Some(enchant) = enchant {
        let main_hand = player["equipment"]["items"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|slot| slot["id"] == HEXCALIBUR)
            .expect("the fixture wields Hexcalibur");
        main_hand["enchant"] = json!(enchant);
    }
    if let Some(imbue) = imbue {
        player["consumables"]["mhImbueId"] = json!(imbue);
    }
    request
}

fn prepared(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"))
}

fn spells(prepared: &Value) -> &Vec<Value> {
    prepared["player"]["spells"].as_array().unwrap()
}

/// The class spell, or the action, at each spellbook position.
fn names(prepared: &Value, positions: impl IntoIterator<Item = usize>) -> Vec<String> {
    let spells = spells(prepared);
    positions
        .into_iter()
        .map(|position| {
            let spell = &spells[position];
            spell["class_spell"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| spell["action_id"].to_string())
        })
        .collect()
}

fn effect<'a>(prepared: &'a Value, key: &str, value: &str) -> &'a Value {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect[key] == value)
        .unwrap_or_else(|| panic!("no effect with {key} {value}"))
}

fn chance_spells(effect: &Value) -> Vec<usize> {
    effect["chances"]
        .as_array()
        .unwrap()
        .iter()
        .map(|chance| chance["spell"].as_u64().unwrap() as usize)
        .collect()
}

fn trigger_spells(effect: &Value) -> Vec<usize> {
    effect["trigger_spells"]
        .as_array()
        .unwrap()
        .iter()
        .map(|spell| spell.as_u64().unwrap() as usize)
        .collect()
}

/// Both seals' hits, and a white swing, are among what the proc rolls on.
fn assert_rolls_on_seals_and_swings(what: &str, rolled: &[String]) {
    for seal in SEAL_HITS {
        assert!(
            rolled.iter().any(|name| name == seal),
            "{what} does not roll on {seal}: {rolled:?}"
        );
    }
    assert!(
        rolled.iter().any(|name| name.contains("OtherActionAttack")),
        "{what} does not roll on swings: {rolled:?}"
    );
}

/// Every rank of both seals' damage is a proc without Suppress Weapon Procs: the flags the Go
/// reference has always given them, which Forever's rules now share.
#[test]
fn seal_hits_are_procs_that_weapon_procs_hear() {
    let prepared = prepared(&request(), Rules::Forever);
    for seal in SEAL_HITS {
        let ranks: Vec<&Value> = spells(&prepared)
            .iter()
            .filter(|spell| spell["class_spell"] == seal)
            .collect();
        assert!(!ranks.is_empty(), "no {seal}");
        for spell in ranks {
            let flags = spell["flags"].as_array().unwrap();
            assert!(flags.contains(&json!("SpellFlagProc")), "{spell}");
            assert!(
                !flags.contains(&json!("SpellFlagSuppressWeaponProcs")),
                "{spell}"
            );
        }
    }
}

#[test]
fn crusader_rolls_on_seal_hits() {
    let prepared = prepared(&wearing(Some(CRUSADER), None), Rules::Forever);
    let crusader = effect(&prepared, "kind", "crusader");
    assert_rolls_on_seals_and_swings("Crusader", &names(&prepared, chance_spells(crusader)));
}

#[test]
fn fiery_weapon_rolls_on_seal_hits() {
    let prepared = prepared(&wearing(Some(FIERY_WEAPON), None), Rules::Forever);
    let fiery = effect(&prepared, "trigger_aura", "Enchant Weapon - Fiery Weapon");
    assert_rolls_on_seals_and_swings("Fiery Weapon", &names(&prepared, chance_spells(fiery)));
}

#[test]
fn the_oils_roll_on_seal_hits() {
    for (request, oil) in [
        (request(), "Shadow Oil (main hand)"),
        (wearing(None, Some(FROST_OIL)), "Frost Oil (main hand)"),
    ] {
        let prepared = prepared(&request, Rules::Forever);
        let oil_effect = effect(&prepared, "trigger_aura", oil);
        assert_rolls_on_seals_and_swings(oil, &names(&prepared, trigger_spells(oil_effect)));
    }
}

#[test]
fn chance_on_hit_items_roll_on_seal_hits() {
    let prepared = prepared(&request(), Rules::Forever);
    let hexcalibur = effect(&prepared, "trigger_aura", "Hexcalibur");
    assert_rolls_on_seals_and_swings("Hexcalibur", &names(&prepared, chance_spells(hexcalibur)));
}

/// In the same fights a Windfury Totem attack follows 14.1% of a seal user's swings with a seal
/// hit and 13.4% of those without: the totem still skips the seal hits.
#[test]
fn windfury_totem_skips_seal_hits() {
    let prepared = prepared(&request(), Rules::Forever);
    let windfury = effect(&prepared, "kind", "windfury_totem");
    let heard = names(&prepared, trigger_spells(windfury));
    assert!(
        heard.iter().any(|name| name.contains("OtherActionAttack")),
        "{heard:?}"
    );
    for seal in SEAL_HITS {
        assert!(!heard.iter().any(|name| name == seal), "{heard:?}");
    }
}
