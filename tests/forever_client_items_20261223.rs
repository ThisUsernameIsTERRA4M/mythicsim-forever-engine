//! Legwraps of Gathering Flame (278970), an item level 72 drop of Umbrinoth in the Barrow Deeps.
//! Two Mage sims of 22 December 2026 were refused with "no item with id 278970".
//!
//! Wowhead's Forever tooltip of 23 December 2026: required level 60, cloth legs, 97 Armor, +25
//! Stamina, +17 Intellect, 1.0% critical strike, and "Increases healing done by up to 44 and
//! damage done by up to 15 for all magical spells and effects. When you have not moved for 5 sec,
//! this effect is doubled." The live client's ItemSparse row for build 1.60.1.71542 has the same
//! three stats, spell 1309241 states the 44 and 15, and spell 1309243 is the second aura with the
//! same two effects that makes the doubling.
//!
//! Pauldrons of Shattered Summits (278915), another item level 72 drop of Umbrinoth: plate
//! shoulders, 610 Armor, +23 Strength, 1.1% hit, 1.5% critical strike and "Strength increased by
//! 6 in Mountainous areas."
//!
//! Gorget of Remorse (278475) states -5 Spirit beside its bonuses, which its row left out.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const LEGWRAPS: i64 = 278970;

const LEGS: usize = 8;

const PAULDRONS: i64 = 278915;

const SHOULDER: usize = 2;

const GORGET: i64 = 278475;

const NECK: usize = 1;

fn player(request: &mut Value) -> &mut Value {
    &mut request["raid"]["parties"][0]["players"][0]
}

/// A board fixture without buffs, wearing `item` in `slot` or nothing there.
fn wearing(fixture: &str, slot: usize, item: i64) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("fixtures/mage/prepared-v2/{fixture}.request.json"));
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(200);
    request["raid"]["buffs"] = json!({});
    request["raid"]["parties"][0]["buffs"] = json!({});
    let player = player(&mut request);
    player["buffs"] = json!({});
    player["equipment"]["items"][slot] = if item == 0 {
        json!({})
    } else {
        json!({ "id": item })
    };
    request
}

fn mage(legs: i64) -> Value {
    wearing("board-fire-mage-20261221", LEGS, legs)
}

fn warrior(slot: usize, item: i64) -> Value {
    wearing("board-warrior-20261126", slot, item)
}

fn prepare(request: &Value) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err}"))
}

fn dps(prepared: &Value) -> f64 {
    let prepared: PreparedV2 = serde_json::from_value(prepared.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    result["raidMetrics"]["parties"][0]["players"][0]["dps"]["avg"]
        .as_f64()
        .unwrap()
}

fn stat(prepared: &Value, name: &str) -> f64 {
    prepared["player"]["stats"][name].as_f64().unwrap_or(0.0)
}

fn gain(with: &Value, without: &Value, name: &str) -> f64 {
    stat(with, name) - stat(without, name)
}

#[test]
fn a_player_who_stands_still_has_the_doubled_effect() {
    let without = prepare(&mage(0));
    let with = prepare(&mage(LEGWRAPS));
    assert_eq!(gain(&with, &without, "SpellDamage"), 30.0);
    assert_eq!(gain(&with, &without, "HealingPower"), 88.0);
    assert_eq!(gain(&with, &without, "Armor"), 97.0);
    assert!(gain(&with, &without, "Stamina") >= 25.0);
    assert!(gain(&with, &without, "Intellect") >= 17.0);
    assert!(dps(&with) > dps(&without));
}

#[test]
fn an_unreachable_move_does_not_remove_the_legwraps_bonus() {
    let mut request = mage(LEGWRAPS);
    request["simOptions"]["randomSeed"] = json!(42);
    request["encounter"]["duration"] = json!(120);
    request["encounter"]["durationVariation"] = json!(0);
    let still = prepare(&request);
    player(&mut request)["rotation"]["priorityList"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "action": {
            "condition": {"cmp": {"lhs": {"const": {"val": "1"}}, "op": "OpLt", "rhs": {"const": {"val": "0"}}}},
            "move": { "rangeFromTarget": { "const": { "val": "5" } } }
        }}));
    let never = prepare(&request);
    assert_eq!(gain(&never, &still, "SpellDamage"), 0.0);
    assert_eq!(gain(&never, &still, "HealingPower"), 0.0);
    // With all temporary effects off, the base half must still be present.
    let base = prepare(&mage(0));
    let stats = never["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "stat_auras")
        .unwrap();
    let moving = &stats["combos"][0];
    assert_eq!(
        moving["SpellDamage"].as_f64().unwrap() - stat(&base, "SpellDamage"),
        15.0
    );
    assert_eq!(
        moving["HealingPower"].as_f64().unwrap() - stat(&base, "HealingPower"),
        44.0
    );
    assert_eq!(dps(&never), dps(&still));
}

fn stationary_uptime(moves: &[(&str, &str)]) -> f64 {
    let mut request = mage(LEGWRAPS);
    request["simOptions"]["iterations"] = json!(4);
    request["encounter"]["duration"] = json!(20);
    request["encounter"]["durationVariation"] = json!(0);
    let actions: Vec<_> = moves
        .iter()
        .map(|(at, duration)| {
            json!({
                "doAtValue": {"const": {"val": at}},
                "action": {"moveDuration": {"duration": {"const": {"val": duration}}}}
            })
        })
        .collect();
    player(&mut request)["rotation"]["prepullActions"] = json!(actions);
    let prepared: PreparedV2 = serde_json::from_value(prepare(&request)).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    let auras = result["raidMetrics"]["parties"][0]["players"][0]["auras"]
        .as_array()
        .unwrap();
    auras
        .iter()
        .find(|a| a["id"]["spellId"] == 1309243)
        .expect("the stationary bonus")["uptimeSecondsAvg"]
        .as_f64()
        .unwrap()
}

#[test]
fn the_legwraps_bonus_returns_five_seconds_after_the_last_stop() {
    // A move ending one second before the pull leaves four seconds to wait.
    assert_eq!(stationary_uptime(&[("-3s", "2s")]), 16.0);
    // The recovery from the first stop would fire one second after the pull.
    assert_eq!(stationary_uptime(&[("-5s", "1s"), ("-2s", "1s")]), 16.0);
}

#[test]
fn pauldrons_of_shattered_summits_add_strength_in_mountainous_areas() {
    let in_area = |item, area: Option<&str>| {
        let mut request = warrior(SHOULDER, item);
        if let Some(area) = area {
            request["encounter"]["areaTypes"] = json!([area]);
        }
        prepare(&request)
    };
    let (without, with) = (in_area(0, None), in_area(PAULDRONS, None));
    assert_eq!(gain(&with, &without, "Strength"), 23.0);
    assert_eq!(gain(&with, &without, "Armor"), 610.0);
    assert!(dps(&with) > dps(&without));
    let mountain = Some("AreaTypeMountainous");
    let (without, with) = (in_area(0, mountain), in_area(PAULDRONS, mountain));
    assert_eq!(gain(&with, &without, "Strength"), 29.0);
}

#[test]
fn gorget_of_remorse_takes_its_spirit() {
    let without = prepare(&warrior(NECK, 0));
    let with = prepare(&warrior(NECK, GORGET));
    assert_eq!(gain(&with, &without, "Spirit"), -5.0);
    assert_eq!(gain(&with, &without, "Strength"), 17.0);
}
