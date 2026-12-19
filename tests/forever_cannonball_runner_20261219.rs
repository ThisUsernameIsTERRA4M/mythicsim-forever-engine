//! Cannonball Runner (13382) under Forever's rules (`docs/mechanics.md`, December 19, 2026): its
//! use summons the Scarlet Cannon for 10 sec (Spell 6251), which chain casts Cannon Fire (Spell
//! 17501, a 1 sec cast of 85 to 139 Holy on every enemy within 5 yd of the target), twice the
//! damage against Undead (SpellEffect 1351920, base points 2). The cannon's rate, its crit and
//! its hit come from Forever's combat logs: the first cast begins 0.4 sec after the summon, each
//! next one 0.615 sec after the last ends, no hit misses, 3.6% crit on a boss for twice the
//! damage.
//!
//! The character is the Enhancement Shaman of `fixtures/class-tuning-20261204`, wearing the
//! trinket beside its own gear.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const SHAMAN: &str = "class-tuning-20261204/enhancement-shaman";
const CANNONBALL_RUNNER: i64 = 13382;
const CANNON_FIRE: i64 = 17501;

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
fn wearing() -> Value {
    let mut request = request(SHAMAN);
    request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": CANNONBALL_RUNNER }));
    request
}

fn with_mob_type(mut request: Value, mob_type: &str) -> Value {
    for target in request["encounter"]["targets"].as_array_mut().unwrap() {
        target["mobType"] = json!(mob_type);
    }
    request
}

fn with_targets(mut request: Value, count: usize) -> Value {
    let first = request["encounter"]["targets"][0].clone();
    request["encounter"]["targets"] = json!(vec![first; count]);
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

/// The cannon's exported effect, if the item has one.
fn cannon(prepared: &Value) -> Option<&Value> {
    let found: Vec<&Value> = prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|effect| effect["item_id"] == CANNONBALL_RUNNER)
        .collect();
    assert!(found.len() <= 1, "{found:?}");
    found.first().copied()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

/// The use summons the cannon for the row's 10 sec, and Cannon Fire rolls the row's 85.12 to
/// 138.88.
#[test]
fn the_use_summons_the_cannon() {
    let prepared = prepared(&wearing());
    let effect = cannon(&prepared).expect("the cannon's effect");
    assert_eq!(effect["kind"], "scarlet_cannon");
    assert!(effect["pet"]
        .as_str()
        .unwrap()
        .ends_with(" - Scarlet Cannon"));
    assert_eq!(effect["duration_ns"], 10_000_000_000_i64);
    assert_eq!(effect["cannon_fire_spell_id"], CANNON_FIRE);
    assert_eq!(effect["first_cast_delay_ns"], 400_000_000_i64);
    assert_eq!(effect["recast_delay_ns"], 615_000_000_i64);
    let (min, max) = (
        effect["min_damage"].as_f64().unwrap(),
        effect["max_damage"].as_f64().unwrap(),
    );
    assert!(close(min, 85.12) && close(max, 138.88), "{min} to {max}");
}

/// Twice the damage when every target is Undead; any other type keeps the row's.
#[test]
fn the_cannon_doubles_against_undead() {
    let undead = prepared(&with_mob_type(wearing(), "MobTypeUndead"));
    let effect = cannon(&undead).unwrap();
    let (min, max) = (
        effect["min_damage"].as_f64().unwrap(),
        effect["max_damage"].as_f64().unwrap(),
    );
    assert!(close(min, 170.24) && close(max, 277.76), "{min} to {max}");
    let demon = prepared(&with_mob_type(wearing(), "MobTypeDemon"));
    assert!(close(
        cannon(&demon).unwrap()["max_damage"].as_f64().unwrap(),
        138.88
    ));
}

/// The reference's rules register no use for the item, as before.
#[test]
fn the_reference_registers_no_cannon() {
    assert!(cannon(&prepared_with(&wearing(), Rules::GoReference)).is_none());
}

/// Cannon Fire's metrics in a fight: uses of the trinket and, for each target, the cannon's
/// casts, landed hits, crits, misses and damage.
struct Fired {
    uses: f64,
    casts: f64,
    hits: f64,
    crits: f64,
    misses: f64,
    damage: f64,
    /// Per target, the hits and crits that landed on it.
    per_target: Vec<f64>,
}

fn fight(request: &Value) -> Fired {
    let gated: PreparedV2 = serde_json::from_value(prepared(request)).unwrap();
    let result = simulate_prepared(&gated).unwrap().result;
    let player = &result["raidMetrics"]["parties"][0]["players"][0];
    let sum = |actions: &Value, pick: &dyn Fn(&Value) -> bool, key: &str| -> f64 {
        actions
            .as_array()
            .unwrap()
            .iter()
            .filter(|action| pick(action))
            .flat_map(|action| action["targets"].as_array().unwrap())
            .map(|target| target[key].as_f64().unwrap_or(0.0))
            .sum()
    };
    let uses = sum(
        &player["actions"],
        &|action| action["id"]["itemId"] == CANNONBALL_RUNNER,
        "casts",
    );
    let pet = player["pets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|pet| {
            pet["name"]
                .as_str()
                .unwrap_or("")
                .ends_with("Scarlet Cannon")
        })
        .expect("the cannon's metrics");
    let fire = |action: &Value| action["id"]["spellId"] == CANNON_FIRE;
    let per_target = pet["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| fire(action))
        .flat_map(|action| action["targets"].as_array().unwrap())
        .map(|target| {
            target["hits"].as_f64().unwrap_or(0.0) + target["crits"].as_f64().unwrap_or(0.0)
        })
        .collect();
    Fired {
        uses,
        casts: sum(&pet["actions"], &fire, "casts"),
        hits: sum(&pet["actions"], &fire, "hits"),
        crits: sum(&pet["actions"], &fire, "crits"),
        misses: sum(&pet["actions"], &fire, "misses"),
        damage: sum(&pet["actions"], &fire, "damage"),
        per_target,
    }
}

/// Each use fires six Cannon Fires, none of which misses; about 3.6% crit, and the average hit is
/// the row's 112 (crits twice it) times the fixture's Curse of the Elements, whose Forever rank
/// (1311680, SpellEffect 1342154: 10% on school mask 126) takes Holy too: 123.2. The cannon
/// takes the target's modifiers, as the logs' hits on cursed targets do.
#[test]
fn the_cannon_fires_six_times_and_never_misses() {
    let mut request = wearing();
    request["simOptions"]["iterations"] = json!(400);
    let fired = fight(&request);
    assert!(fired.uses >= 400.0, "{} uses", fired.uses);
    assert_eq!(fired.casts, 6.0 * fired.uses, "{} casts", fired.casts);
    assert_eq!(fired.misses, 0.0);
    assert_eq!(fired.hits + fired.crits, fired.casts);
    let crit = fired.crits / fired.casts;
    assert!((0.02..0.055).contains(&crit), "crit {crit}");
    let average = fired.damage / (fired.hits + 2.0 * fired.crits);
    assert!((119.0..127.5).contains(&average), "average hit {average}");
}

/// Every cast lands on each of several targets.
#[test]
fn the_cannon_hits_every_target() {
    let mut request = with_targets(wearing(), 3);
    request["simOptions"]["iterations"] = json!(20);
    let fired = fight(&request);
    let landed: Vec<f64> = fired
        .per_target
        .iter()
        .copied()
        .filter(|n| *n > 0.0)
        .collect();
    assert_eq!(landed.len(), 3, "{:?}", fired.per_target);
    for landed in &landed {
        assert_eq!(*landed, fired.casts, "{:?}", fired.per_target);
    }
}

/// Twice the damage against Undead, with the same seed.
#[test]
fn the_fight_doubles_against_undead() {
    let plain = fight(&wearing());
    let undead = fight(&with_mob_type(wearing(), "MobTypeUndead"));
    assert_eq!(plain.casts, undead.casts);
    let ratio = undead.damage / plain.damage;
    assert!((1.8..2.2).contains(&ratio), "ratio {ratio}");
}
