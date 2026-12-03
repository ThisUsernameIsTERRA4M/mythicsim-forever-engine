//! Highborne Research Tablet (260205): "Equip: Chance on hit to deal 69 to 81 Arcane damage."
//! Its client row states no rate (`ProcChance` 100), so it rolled the 1.08 procs a minute assumed
//! for such a chance on hit. Public Forever dungeon logs of 24 November to 3 December 2026 count
//! 2.75 a minute on the rogues and warriors who wear it (3,311 landed procs in 30,801 landed melee
//! hits on 13 players, `MEASURED_CHANCE_ON_HIT_PPM`).

use forever_engine::{prepare_json_with, simulate_prepared, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

const TABLET: i64 = 260205;
const ANCIENT_POWER: i64 = 1265634;

fn board(name: &str, iterations: u32) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "fixtures/mage/prepared-v2/board-{name}-20261119.request.json"
    ));
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(iterations);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    request
}

fn wearing_tablet(name: &str, iterations: u32) -> Value {
    let mut request = board(name, iterations);
    request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": TABLET }));
    request
}

fn prepared(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

/// Each hand rolls 2.75 procs a minute of its own speed.
#[test]
fn the_tablet_rolls_its_measured_rate_on_each_hand() {
    let prepared = prepared(&wearing_tablet("warrior", 1), Rules::Forever);
    let speeds: Vec<f64> = ["main_hand", "off_hand"]
        .iter()
        .filter_map(|hand| prepared["melee"][hand]["swing_speed"].as_f64())
        .collect();
    assert!(!speeds.is_empty());
    let proc = prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| {
            effect["trigger_aura"]
                .as_str()
                .is_some_and(|aura| aura.contains("Highborne Research Tablet"))
        })
        .expect("the tablet's chance on hit");
    let chances = proc["chances"].as_array().unwrap();
    assert!(!chances.is_empty());
    for chance in chances {
        let chance = chance["chance"].as_f64().unwrap();
        assert!(
            speeds
                .iter()
                .any(|speed| (chance - 2.75 * speed / 60.0).abs() < 1e-9),
            "{chance} is not 2.75 a minute of {speeds:?}"
        );
    }
}

/// Over a fight the tablet lands about 10% of the wearer's landed melee hits, as the logs count.
#[test]
fn the_tablet_procs_on_about_a_tenth_of_landed_hits() {
    let value = prepared(&wearing_tablet("warrior", 200), Rules::Forever);
    let prepared = serde_json::from_value(value).unwrap();
    let result = simulate_prepared(&prepared).unwrap().result;
    let player = &result["raidMetrics"]["parties"][0]["players"][0];
    let mut procs = 0.0;
    let mut landed = 0.0;
    for action in player["actions"].as_array().unwrap() {
        let id = &action["id"];
        let target = &action["targets"][0];
        let count = |key: &str| target[key].as_f64().unwrap_or(0.0);
        if id["spellId"] == ANCIENT_POWER {
            procs += count("hits") + count("crits") + count("misses");
        } else if id["otherId"] == "OtherActionAttack" || id["spellId"].is_i64() {
            landed += count("hits") + count("crits") + count("glances") + count("blocks");
        }
    }
    let share = procs / landed;
    assert!(
        (0.06..0.14).contains(&share),
        "{procs} procs in {landed} hits"
    );
}
