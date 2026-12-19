//! Blackhand's Breadth (13965) under Forever's rules (`docs/mechanics.md`, December 19, 2026):
//! its use marks the target for 20 sec, 5% more crit chance for the wearer's hits against it and
//! 10% against Orcs and Ogres (Spell 1318944, SpellEffect 1352648 base points 5, client
//! 1.60.1.71542; the doubling is the description's literal). The fight takes it as an aura of a
//! crit bonus on each of the wearer's spells that hits an enemy (`spell_mod_aura_on_use`).
//!
//! The characters are the Enhancement Shaman and the Holy Paladin of
//! `fixtures/class-tuning-20261204`, each wearing the trinket beside their own gear.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const SHAMAN: &str = "class-tuning-20261204/enhancement-shaman";
const HOLY_PALADIN: &str = "class-tuning-20261204/holy-paladin";
const BLACKHANDS_BREADTH: i64 = 13965;

fn request(fixture: &str) -> Value {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("fixtures/{fixture}.request.json"));
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(20);
    let player = request["raid"]["parties"][0]["players"][0]
        .as_object_mut()
        .unwrap();
    player.remove("itemSwap");
    player.insert("enableItemSwap".to_string(), json!(false));
    request
}

/// The fixture's character with the trinket in its second trinket slot.
fn wearing(fixture: &str) -> Value {
    let mut request = request(fixture);
    request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": BLACKHANDS_BREADTH }));
    request
}

fn with_families(mut request: Value, families: &[&str]) -> Value {
    for target in request["encounter"]["targets"].as_array_mut().unwrap() {
        target["creatureFamilies"] = json!(families);
    }
    request
}

fn with_mob_type(mut request: Value, mob_type: &str) -> Value {
    for target in request["encounter"]["targets"].as_array_mut().unwrap() {
        target["mobType"] = json!(mob_type);
    }
    request
}

fn prepared_with(request: &Value, rules: Rules) -> Value {
    let value = prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"));
    let gated: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&gated).unwrap_or_else(|err| panic!("{err:?}"));
    value
}

fn prepared(request: &Value) -> Value {
    prepared_with(request, Rules::Forever)
}

/// The mark's exported effect, if the item has one.
fn mark(prepared: &Value) -> Option<&Value> {
    let found: Vec<&Value> = prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|effect| effect["item_id"] == BLACKHANDS_BREADTH)
        .collect();
    assert!(found.len() <= 1, "{found:?}");
    found.first().copied()
}

/// The crit bonus the mark adds, the same on every spell it changes.
fn mark_crit(prepared: &Value) -> f64 {
    let mark = mark(prepared).expect("the mark's effect");
    assert_eq!(mark["kind"], "spell_mod_aura_on_use");
    assert_eq!(mark["aura"], "Blackhand's Breadth");
    let changes = mark["changes"].as_array().unwrap();
    assert!(!changes.is_empty());
    let value = changes[0]["value"].as_f64().unwrap();
    for change in changes {
        assert_eq!(change["kind"], "bonus_crit_percent", "{change}");
        assert_eq!(change["value"].as_f64(), Some(value), "{change}");
    }
    value
}

/// The player's spells the mark changes and the ones it leaves alone.
fn split_spells(prepared: &Value) -> (Vec<&Value>, Vec<&Value>) {
    let changed: Vec<usize> = mark(prepared).unwrap()["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|change| change["spell"].as_u64().unwrap() as usize)
        .collect();
    let (mut marked, mut left) = (Vec::new(), Vec::new());
    for (index, spell) in prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        if changed.contains(&index) {
            marked.push(spell);
        } else {
            left.push(spell);
        }
    }
    (marked, left)
}

fn masks(spell: &Value) -> Vec<&str> {
    spell["proc_mask"]
        .as_array()
        .map(|masks| masks.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// The 5% of the row against any target, the melee swings and the spells included.
#[test]
fn the_mark_adds_five_percent_crit() {
    let prepared = prepared(&wearing(SHAMAN));
    assert_eq!(mark_crit(&prepared), 5.0);
    let (changed, _) = split_spells(&prepared);
    for mask in [
        "ProcMaskMeleeMHAuto",
        "ProcMaskMeleeOHAuto",
        "ProcMaskSpellDamage",
    ] {
        assert!(
            changed.iter().any(|spell| masks(spell).contains(&mask)),
            "{mask}"
        );
    }
}

/// Doubled when every target is an Orc or an Ogre, beside another family too; any other family or
/// creature type keeps the 5%.
#[test]
fn the_mark_doubles_against_orcs_and_ogres() {
    let plain = wearing(SHAMAN);
    for families in [
        &["CreatureFamilyOrc"][..],
        &["CreatureFamilyOgre"][..],
        &["CreatureFamilyTroll", "CreatureFamilyOgre"][..],
    ] {
        let versus = prepared(&with_families(plain.clone(), families));
        assert_eq!(mark_crit(&versus), 10.0, "{families:?}");
    }
    for families in [&["CreatureFamilyTroll"][..], &["CreatureFamilyUnknown"][..]] {
        let other = prepared(&with_families(plain.clone(), families));
        assert_eq!(mark_crit(&other), 5.0, "{families:?}");
    }
    let undead = prepared(&with_mob_type(plain, "MobTypeUndead"));
    assert_eq!(mark_crit(&undead), 5.0);
}

/// A heal lands on a friend, never on the marked enemy: the mark leaves the heals alone.
#[test]
fn the_mark_leaves_heals_alone() {
    let prepared = prepared(&wearing(HOLY_PALADIN));
    assert_eq!(mark_crit(&prepared), 5.0);
    let (changed, unchanged) = split_spells(&prepared);
    assert!(changed
        .iter()
        .all(|spell| !masks(spell).contains(&"ProcMaskSpellHealing")));
    assert!(unchanged
        .iter()
        .any(|spell| masks(spell).contains(&"ProcMaskSpellHealing")));
}

/// The reference's rules register no use for the item, as before.
#[test]
fn the_reference_registers_no_mark() {
    assert!(mark(&prepared_with(&wearing(SHAMAN), Rules::GoReference)).is_none());
}

/// The fight uses the trinket and its swings crit more often against an Ogre than against a
/// Troll, with the same seed.
#[test]
fn the_fight_uses_the_mark() {
    let mut runs = Vec::new();
    for family in ["CreatureFamilyTroll", "CreatureFamilyOgre"] {
        let mut request = with_families(wearing(SHAMAN), &[family]);
        request["simOptions"]["iterations"] = json!(200);
        let gated: PreparedV2 = serde_json::from_value(prepared(&request)).unwrap();
        let result = simulate_prepared(&gated).unwrap().result;
        let player = &result["raidMetrics"]["parties"][0]["players"][0];
        let actions = player["actions"].as_array().unwrap();
        let uses: f64 = actions
            .iter()
            .filter(|action| action["id"]["itemId"] == BLACKHANDS_BREADTH)
            .flat_map(|action| action["targets"].as_array().unwrap())
            .map(|target| target["casts"].as_f64().unwrap_or(0.0))
            .sum();
        assert!(uses >= 200.0, "{family}: {uses} uses");
        let (mut crits, mut swings) = (0.0, 0.0);
        for target in actions
            .iter()
            .filter(|action| action["id"]["otherId"] == "OtherActionAttack")
            .flat_map(|action| action["targets"].as_array().unwrap())
        {
            crits += target["crits"].as_f64().unwrap_or(0.0);
            swings +=
                target["hits"].as_f64().unwrap_or(0.0) + target["crits"].as_f64().unwrap_or(0.0);
        }
        runs.push(crits / swings);
    }
    assert!(runs[1] > runs[0], "{runs:?}");
}
