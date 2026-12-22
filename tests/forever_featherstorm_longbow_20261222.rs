//! Featherstorm Longbow (278219), a bow of the Forever raids: "Chance on hit: Strike your ranged
//! target with a Storm Shot for 90 to 134 Nature damage." Its client row (1306765, SpellEffect
//! 1334310 of client 1.60.1.71542) is a Nature hit of 112 with variance 0.39 and states no rate.
//! Under Forever's rules it procs at the 1.95 a minute of its 2.9 s speed its public raid logs
//! show (`shared_items::MEASURED_CHANCE_ON_HIT_PPM`: 2,217 procs on 23,705 rolled hits of 18
//! hunters, 9.35% of them), on the hits the logs show rolling it: Auto Shot, Arcane Shot, Aimed
//! Shot, Sniper Shot, each Multi-Shot target and Serpent Sting. Before, the bow was worn without
//! its proc.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const FEATHERSTORM_LONGBOW: i64 = 278219;
const STORM_SHOT: i64 = 1306765;
const EAGLEHORN_LONG_BOW: i64 = 13023;
const SPEED: f64 = 2.9;
const PPM: f64 = 1.95;

/// The live Marksmanship turret board request of 4 December 2026, which wears Eaglehorn Long Bow.
fn turret(iterations: u32) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/hunter-tuning-20261204/hunter-turret.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(iterations);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    request
}

/// The turret request with Featherstorm Longbow in place of its Eaglehorn Long Bow.
fn turret_with_featherstorm(iterations: u32) -> Value {
    let mut request = turret(iterations);
    let ranged = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|item| item["id"] == EAGLEHORN_LONG_BOW)
        .expect("the turret request wears Eaglehorn Long Bow");
    *ranged = json!({ "id": FEATHERSTORM_LONGBOW });
    request
}

fn prepared(request: &Value) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err}"))
}

fn simulate(value: &Value) -> Value {
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    result["raidMetrics"]["parties"][0]["players"][0].clone()
}

/// What one action did to its targets over the run, summed: `metric` is a key of the action's
/// per target counts ("hits", "crits", "misses", "damage", "critDamage").
fn summed(action: &Value, metric: &str) -> f64 {
    action["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|target| target[metric].as_f64().unwrap_or(0.0))
        .sum()
}

fn storm_shot(player: &Value) -> Option<&Value> {
    player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|action| action["id"]["spellId"] == STORM_SHOT)
}

/// The bow's chance on hit in a prepared fight.
fn bow_proc(prepared: &Value) -> &Value {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| {
            effect["trigger_aura"]
                .as_str()
                .is_some_and(|aura| aura.contains("Featherstorm Longbow"))
        })
        .expect("the bow's chance on hit")
}

/// The bow rolls 1.95 procs a minute of its own 2.9 second speed on every hit that rolls it.
#[test]
fn the_longbow_rolls_its_measured_rate() {
    let prepared = prepared(&turret_with_featherstorm(1));
    let proc = bow_proc(&prepared);
    let chances = proc["chances"].as_array().unwrap();
    // Auto Shot and the request's Arcane Shot, Aimed Shot, Multi-Shot and Serpent Sting.
    assert_eq!(chances.len(), 5);
    for chance in chances {
        let chance = chance["chance"].as_f64().unwrap();
        assert!(
            (chance - PPM * SPEED / 60.0).abs() < 1e-9,
            "{chance} is not {PPM} a minute of {SPEED} s"
        );
    }
}

/// Over many fights Storm Shot fires on about 9.4% of the hits that roll it, as the logs count
/// (9.35%, 8.5% to 11.7% by wearer): the landed shots and the Serpent Stings cast.
#[test]
fn storm_shot_fires_on_about_a_tenth_of_rolled_hits() {
    let player = simulate(&prepared(&turret_with_featherstorm(400)));
    let storm = storm_shot(&player).expect("Storm Shot is cast");
    let procs = summed(storm, "hits") + summed(storm, "crits") + summed(storm, "misses");
    let mut rolled = 0.0;
    for action in player["actions"].as_array().unwrap() {
        let id = &action["id"];
        let spell = id["spellId"].as_i64().unwrap_or(0);
        if id["otherId"] == "OtherActionShoot" || SHOTS.contains(&spell) {
            rolled += summed(action, "hits") + summed(action, "crits");
        } else if SERPENT_STING.contains(&spell) {
            rolled += summed(action, "casts");
        }
    }
    let share = procs / rolled;
    assert!(
        (0.085..0.103).contains(&share),
        "{procs} procs on {rolled} rolled hits, {share}"
    );
}

/// The ranks of Arcane Shot, Aimed Shot and Multi-Shot, and Sniper Shot: with Auto Shot, the
/// shots whose landed hits roll the bow.
const SHOTS: [i64; 21] = [
    3044, 14281, 14282, 14283, 14284, 14285, 14286, 14287, 19434, 20900, 20901, 20902, 20903,
    20904, 2643, 14288, 14289, 14290, 25294, 1310786, 1310687,
];

/// The ranks of Serpent Sting, which rolls the bow as it goes on and whose result lists its casts
/// and ticks.
const SERPENT_STING: [i64; 9] = [1978, 13549, 13550, 13551, 13552, 13553, 13554, 13555, 25295];

/// A Storm Shot that lands deals the tooltip's 90 to 134 before the target's and the wearer's
/// modifiers, with no spell power or attack power share.
#[test]
fn storm_shot_deals_its_tooltip_damage() {
    let prepared = prepared(&turret_with_featherstorm(1));
    let spell = prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|spell| spell["action_id"]["spell_id"] == STORM_SHOT)
        .expect("Storm Shot is prepared");
    assert_eq!(spell["school"], 8, "Nature");
    assert_eq!(spell["defense_type"], "DefenseTypeMagic");
    assert_eq!(spell["bonus_coefficient"], 0.0);
    assert_eq!(spell["damage_multiplier"], 1.0);
    let proc = bow_proc(&prepared);
    let (average, variance) = (
        proc["average"].as_f64().unwrap(),
        proc["variance"].as_f64().unwrap(),
    );
    assert_eq!(average, 112.0);
    let (low, high) = (
        average * (1.0 - variance / 2.0),
        average * (1.0 + variance / 2.0),
    );
    assert_eq!((low.round(), high.round()), (90.0, 134.0));
}

/// The same hunter with the bow it had prepares no Storm Shot and casts none.
#[test]
fn another_bow_casts_no_storm_shot() {
    let prepared = prepared(&turret(20));
    assert!(!prepared.to_string().contains(&STORM_SHOT.to_string()));
    assert!(storm_shot(&simulate(&prepared)).is_none());
}
