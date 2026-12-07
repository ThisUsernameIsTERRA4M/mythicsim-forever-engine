//! Bonus weapon DPS in a request's `bonusStats.pseudoStats`, which stat weights move to weigh one
//! point of main hand, off hand and ranged weapon DPS (7 December 2026).
//!
//! Go reads `PseudoStatMainHandDps`, `PseudoStatOffHandDps` and `PseudoStatRangedDps` into
//! `BonusMHDps`, `BonusOHDps` and `BonusRangedDps` (character.go 153 to 165), and
//! `newWeaponFromItem` adds each times the weapon's speed to both ends of its damage. A weapon's
//! DPS is its mean damage over its speed, so a bonus of 1 is one more weapon DPS whatever the
//! speed. The other pseudo stats stay refused.
//!
//! The fixtures are the live Rogue and Hunter board requests of 4 December 2026.

use forever_engine::{
    contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::Value;
use std::{fs, path::Path};

const MAIN_HAND_DPS: usize = 0;
const OFF_HAND_DPS: usize = 1;
const RANGED_DPS: usize = 2;
const SPELL_HIT_PERCENT: usize = 13;

fn request(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("fixtures/{path}.request.json"));
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn with_pseudo(mut request: Value, index: usize, value: f64) -> Value {
    let mut pseudo = vec![0.0; 28];
    pseudo[index] = value;
    request["raid"]["parties"][0]["players"][0]["bonusStats"]["pseudoStats"] = pseudo.into();
    request
}

fn prepare(request: &Value) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

fn weapon(prepared: &Value, hand: &str) -> (f64, f64, f64) {
    let weapon = &prepared["melee"][hand];
    let number = |key: &str| {
        weapon[key]
            .as_f64()
            .unwrap_or_else(|| panic!("no {hand} {key} in {weapon}"))
    };
    (
        number("base_damage_min"),
        number("base_damage_max"),
        number("swing_speed"),
    )
}

fn dps(mut request: Value) -> f64 {
    request["simOptions"]["iterations"] = 400.into();
    request["simOptions"]["debugFirstIteration"] = false.into();
    let prepared: PreparedV2 = serde_json::from_value(prepare(&request)).unwrap();
    let report = simulate_prepared(&prepared).unwrap();
    report.result["raidMetrics"]["parties"][0]["players"][0]["dps"]["avg"]
        .as_f64()
        .unwrap()
}

/// A weapon gains the bonus times its speed at both ends, and only that weapon.
fn assert_only_moves(request: &Value, index: usize, moved: &str, hands: &[&str]) {
    let base = prepare(request);
    let with = prepare(&with_pseudo(request.clone(), index, 5.0));
    for hand in hands {
        let (min, max, speed) = weapon(&base, hand);
        let (with_min, with_max, with_speed) = weapon(&with, hand);
        assert_eq!(speed, with_speed, "{hand} speed");
        let gain = if *hand == moved { 5.0 * speed } else { 0.0 };
        assert!(
            (with_min - min - gain).abs() < 1e-9,
            "{hand} min {min} -> {with_min}"
        );
        assert!(
            (with_max - max - gain).abs() < 1e-9,
            "{hand} max {max} -> {with_max}"
        );
        // One more weapon DPS per point: mean damage over speed.
        if *hand == moved {
            let weapon_dps = |min: f64, max: f64| (min + max) / 2.0 / speed;
            assert!((weapon_dps(with_min, with_max) - weapon_dps(min, max) - 5.0).abs() < 1e-9);
        }
    }
}

#[test]
fn a_dual_wielder_takes_main_hand_and_off_hand_weapon_dps() {
    let rogue = request("rogue-tuning-20261204/combat-rogue");
    let hands = ["main_hand", "off_hand"];
    assert_only_moves(&rogue, MAIN_HAND_DPS, "main_hand", &hands);
    assert_only_moves(&rogue, OFF_HAND_DPS, "off_hand", &hands);
    assert_only_moves(&rogue, RANGED_DPS, "none", &hands);
}

#[test]
fn a_hunter_takes_ranged_weapon_dps() {
    let hunter = request("hunter-tuning-20261204/marksmanship-hunter");
    let hands = ["main_hand", "off_hand", "ranged"];
    assert_only_moves(&hunter, RANGED_DPS, "ranged", &hands);
    assert_only_moves(&hunter, MAIN_HAND_DPS, "main_hand", &hands);
    assert_only_moves(&hunter, OFF_HAND_DPS, "off_hand", &hands);
}

#[test]
fn more_weapon_dps_is_more_damage_and_less_is_less() {
    let rogue = request("rogue-tuning-20261204/combat-rogue");
    let base = dps(rogue.clone());
    for index in [MAIN_HAND_DPS, OFF_HAND_DPS] {
        let low = dps(with_pseudo(rogue.clone(), index, -5.0));
        let high = dps(with_pseudo(rogue.clone(), index, 5.0));
        assert!(low < base && base < high, "{index}: {low} {base} {high}");
    }
    // The main hand carries the yellow hits, so its point is worth more than the off hand's.
    let main_hand = dps(with_pseudo(rogue.clone(), MAIN_HAND_DPS, 5.0)) - base;
    let off_hand = dps(with_pseudo(rogue.clone(), OFF_HAND_DPS, 5.0)) - base;
    assert!(main_hand > off_hand, "{main_hand} {off_hand}");

    let hunter = request("hunter-tuning-20261204/marksmanship-hunter");
    let base = dps(hunter.clone());
    let high = dps(with_pseudo(hunter, RANGED_DPS, 5.0));
    assert!(high > base, "{base} {high}");
}

#[test]
fn zero_weapon_dps_prepares_as_no_bonus() {
    let rogue = request("rogue-tuning-20261204/combat-rogue");
    let mut base = prepare(&rogue);
    let mut zero = prepare(&with_pseudo(rogue, MAIN_HAND_DPS, 0.0));
    // The request digest names the request's bytes.
    for prepared in [&mut base, &mut zero] {
        prepared.as_object_mut().unwrap().remove("request_sha256");
    }
    assert_eq!(base, zero);
}

#[test]
fn the_other_pseudo_stats_stay_refused() {
    let rogue = with_pseudo(
        request("rogue-tuning-20261204/combat-rogue"),
        SPELL_HIT_PERCENT,
        1.0,
    );
    let refusal = prepare_json_with(rogue.to_string().as_bytes(), "rust", Rules::Forever)
        .expect_err("a refusal");
    assert!(
        format!("{refusal:?}").contains("bonus pseudo stats other than weapon DPS are unsupported"),
        "{refusal:?}"
    );
}
