//! The item absorbs of Blizzard's WoW Forever hotfixes of 8 December 2026 (Items and Spells),
//! under Forever's rules only: "Arena Grand Master's absorb increased by 25%", "Mark of the Red
//! Flight's Fire damage absorb increased by 25%", "All versions of the Talisman of Arathor and
//! Defiler's Talisman absorb increased by 25%" and "Gnomish Harm Prevention Belt absorb increased
//! by 25%". Client 1.60.1.71427 carries the rows (`prepare::hotfix_113554::ITEM_ABSORBS_20261208`);
//! the reference keeps the frozen ones.
//!
//! The tests dress the Elemental Shaman of `fixtures/forever-gaps/elemental-shaman-the-elements`.

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

const WAIST: usize = 7;
const TRINKET: usize = 13;

fn shaman(slot: usize, item: i64) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/forever-gaps/elemental-shaman-the-elements.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let player = &mut request["raid"]["parties"][0]["players"][0];
    player["consumables"] = json!({});
    let equipment = player["equipment"]["items"].as_array_mut().unwrap();
    equipment.resize(17, json!({}));
    equipment[slot] = json!({ "id": item });
    request
}

/// The average the item's on-use absorb holds, as the exporter describes it.
fn absorb(slot: usize, item: i64, rules: Rules) -> f64 {
    let prepared = prepare_json_with(shaman(slot, item).to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"));
    let absorbs: Vec<f64> = prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|effect| effect["kind"] == "absorb_on_use" && effect["item_id"] == item)
        .map(|effect| effect["average"].as_f64().unwrap())
        .collect();
    assert_eq!(absorbs.len(), 1, "item {item}: {absorbs:?}");
    absorbs[0]
}

/// Each item holds a quarter more under Forever's rules and the frozen amount under the
/// reference's: (slot, item, before, since).
#[test]
fn the_item_absorbs_hold_a_quarter_more() {
    let items = [
        // Arena Grand Master: Aura of Protection.
        (TRINKET, 19024, 1080.0, 1350.0),
        // Gnomish Harm Prevention Belt.
        (WAIST, 10721, 500.0, 625.0),
        // Talisman of Arathor and Defiler's Talisman, the level 60 version.
        (TRINKET, 20071, 616.0, 770.0),
        (TRINKET, 20072, 616.0, 770.0),
    ];
    for (slot, item, before, since) in items {
        assert_eq!(
            absorb(slot, item, Rules::GoReference),
            before,
            "item {item}"
        );
        assert_eq!(absorb(slot, item, Rules::Forever), since, "item {item}");
    }
}

/// Mark of the Red Flight (a live client item, which only Forever's rules dress): 713 Fire
/// damage, 570 before.
#[test]
fn mark_of_the_red_flight_holds_713() {
    assert_eq!(absorb(TRINKET, 282_778, Rules::Forever), 713.0);
}
