//! Dwarven Hand Cannon (2099): "Chance on hit: Fires a Flaming Cannonball at your target for 49
//! Fire damage." Its client row states no rate, so it rolled the 1.08 procs a minute assumed for
//! such a chance on hit. Public Forever dungeon logs listed on 9 December 2026 count 3.8 a minute
//! on the hunters who wear it (8,015 procs in 43,585 landed shots on 55 hunters,
//! `MEASURED_CHANCE_ON_HIT_PPM`), 18.4% of landed shots.

use forever_engine::{prepare_json_with, simulate_prepared, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

const HAND_CANNON: i64 = 2099;
const FLAMING_CANNONBALL: i64 = 29639;
const EAGLEHORN_LONG_BOW: i64 = 13023;

/// The ranks of Arcane Shot, Aimed Shot and Multi-Shot: with Auto Shot, the shots the logs count.
/// The request's other damage (talent and item effects) is not a shot and stays out.
const SHOTS: [i64; 19] = [
    3044, 14281, 14282, 14283, 14284, 14285, 14286, 14287, 19434, 20900, 20901, 20902, 20903,
    20904, 2643, 14288, 14289, 14290, 25294,
];

/// The live Marksmanship turret board request of 4 December 2026 with the Hand Cannon in place
/// of its Eaglehorn Long Bow.
fn turret_with_hand_cannon(iterations: u32) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/hunter-tuning-20261204/hunter-turret.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(iterations);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    let items = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap();
    let ranged = items
        .iter_mut()
        .find(|item| item["id"] == EAGLEHORN_LONG_BOW)
        .expect("the turret request wears Eaglehorn Long Bow");
    *ranged = json!({ "id": HAND_CANNON });
    request
}

fn prepared(request: &Value) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

/// The gun rolls 3.8 procs a minute of its own 2.9 second speed.
#[test]
fn the_hand_cannon_rolls_its_measured_rate() {
    let prepared = prepared(&turret_with_hand_cannon(1));
    let proc = prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| {
            effect["trigger_aura"]
                .as_str()
                .is_some_and(|aura| aura.contains("Dwarven Hand Cannon"))
        })
        .expect("the Hand Cannon's chance on hit");
    let chances = proc["chances"].as_array().unwrap();
    assert!(!chances.is_empty());
    for chance in chances {
        let chance = chance["chance"].as_f64().unwrap();
        assert!(
            (chance - 3.8 * 2.9 / 60.0).abs() < 1e-9,
            "{chance} is not 3.8 a minute of 2.9 s"
        );
    }
}

/// Over a fight the Hand Cannon fires on about 18% of landed shots, as the logs count.
#[test]
fn the_hand_cannon_procs_on_about_a_fifth_of_landed_shots() {
    let value = prepared(&turret_with_hand_cannon(200));
    let prepared = serde_json::from_value(value).unwrap();
    let result = simulate_prepared(&prepared).unwrap().result;
    let player = &result["raidMetrics"]["parties"][0]["players"][0];
    let mut procs = 0.0;
    let mut landed = 0.0;
    for action in player["actions"].as_array().unwrap() {
        let id = &action["id"];
        let target = &action["targets"][0];
        let count = |key: &str| target[key].as_f64().unwrap_or(0.0);
        if id["spellId"] == FLAMING_CANNONBALL {
            procs += count("hits") + count("crits") + count("misses");
        } else if id["otherId"] == "OtherActionShoot"
            || id["spellId"]
                .as_i64()
                .is_some_and(|spell| SHOTS.contains(&spell))
        {
            landed += count("hits") + count("crits");
        }
    }
    let share = procs / landed;
    assert!(
        (0.14..0.23).contains(&share),
        "{procs} procs in {landed} landed shots"
    );
}
