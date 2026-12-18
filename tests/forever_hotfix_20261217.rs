//! Forever's 17 December 2026 hotfixes (blue post "WoW: Forever Hotfixes - December 17, 2026"):
//! "Arcane Wrath now correctly benefits from the Gnome racial Eureka! and the Arcane Subtlety
//! talent." Hotfix push 115188 adds Arcane Wrath's class mask (SpellClassMask_1 32768, every
//! rank 1326079 to 1326082) to the mage Eureka! (1259817) cost and damage effects, rows 1269077
//! and 1269078, and to Arcane Subtlety's threat effect, row 688557. Arcane Subtlety's threat
//! modifier already covers every Arcane spell here, so only Eureka! changes.
//!
//! The Go reference keeps its own rows (`EurekaSpells::under`).

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

const ARCANE_WRATH: i64 = 1326082;
const ARCANE_BLAST: i64 = 1239700;

/// The 19 November Arcane board request as a Gnome, which has Eureka!.
fn gnome_arcane() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/mage/prepared-v2/board-arcane-mage-20261119.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(1);
    request["raid"]["parties"][0]["players"][0]["race"] = json!("RaceGnome");
    request
}

fn prepared(rules: Rules) -> Value {
    prepare_json_with(gnome_arcane().to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

fn position(prepared: &Value, spell_id: i64) -> u64 {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .position(|spell| spell["action_id"]["spell_id"] == spell_id)
        .unwrap_or_else(|| panic!("no spell {spell_id}")) as u64
}

/// The Eureka! effect's `field` spell positions.
fn eureka(prepared: &Value, field: &str) -> Vec<u64> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "eureka")
        .expect("a Gnome has Eureka!")[field]
        .as_array()
        .unwrap()
        .iter()
        .map(|position| position.as_u64().unwrap())
        .collect()
}

#[test]
fn eureka_cuts_arcane_wraths_cost_and_raises_its_damage_under_forever() {
    let forever = prepared(Rules::Forever);
    let wrath = position(&forever, ARCANE_WRATH);
    let blast = position(&forever, ARCANE_BLAST);
    for field in ["cost_spells", "damage_spells"] {
        let spells = eureka(&forever, field);
        assert!(spells.contains(&wrath), "{field}");
        assert!(spells.contains(&blast), "{field}");
    }
    // Its hit is direct only: the tick cancel names it too, as it does Arcane Blast.
    assert!(eureka(&forever, "tick_cancel_spells").contains(&wrath));
}
