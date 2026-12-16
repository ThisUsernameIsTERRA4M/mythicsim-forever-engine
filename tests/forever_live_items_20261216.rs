//! Level 68 Premier armor from the December 16 Forever tooltip refresh.
use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};

fn stats(item: Option<i32>) -> Value {
    let mut request: Value = serde_json::from_str(include_str!(
        "../fixtures/mage/prepared-v2/holy-paladin-healing.request.json"
    ))
    .unwrap();
    let player = &mut request["raid"]["parties"][0]["players"][0];
    player["buffs"] = json!({});
    player["talentsString"] = json!("");
    let mut gear = vec![json!({"id": 19_104})];
    if let Some(id) = item {
        gear.push(json!({"id": id}));
    }
    player["equipment"] = json!({"items": gear});
    let prepared = prepare_json_with(
        &serde_json::to_vec(&request).unwrap(),
        "rust",
        Rules::Forever,
    )
    .unwrap();
    prepared["player"]["stats"].clone()
}

#[test]
fn premier_luminous_wrist_and_waist_use_the_level_68_values() {
    let empty = stats(None);
    for (id, armor, stamina, healing) in [(273_327, 337., 21., 19.), (273_328, 433., 27., 25.)] {
        let equipped = stats(Some(id));
        for (key, expected) in [
            ("Armor", armor),
            ("Stamina", stamina),
            ("HealingPower", healing),
        ] {
            let delta = equipped[key].as_f64().unwrap() - empty[key].as_f64().unwrap_or_default();
            assert!((delta - expected).abs() < 1e-9, "{id} {key}: {delta}");
        }
    }
}

#[test]
fn the_rest_of_the_premier_gear_and_the_signets_use_their_live_values() {
    let empty = stats(None);
    for (id, expected) in [
        // Premier Warlord's Mortarplate Armor, item level 70.
        (
            272_506,
            [("Armor", 792.), ("Strength", 22.), ("Stamina", 35.)],
        ),
        // Premier High Warlord's Shield Wall, item level 68.
        (
            272_591,
            [("Armor", 2575.), ("Strength", 9.), ("Stamina", 21.)],
        ),
        // Premier Centurion's Linked Boots, whose live row was still item level 65.
        (
            272_538,
            [("Armor", 298.), ("Strength", 13.), ("Stamina", 22.)],
        ),
    ] {
        let equipped = stats(Some(id));
        for (key, expected) in expected {
            let delta = equipped[key].as_f64().unwrap() - empty[key].as_f64().unwrap_or_default();
            assert!((delta - expected).abs() < 1e-9, "{id} {key}: {delta}");
        }
    }
}
