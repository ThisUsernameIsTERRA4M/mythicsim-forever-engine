//! Forever's Spirit regeneration of 5 December 2026, from Blizzard's Profile API
//! (`/profile/wow/character/{name}-{surname}/statistics`, namespace `profile-forever-{region}`),
//! read on 5 December 2026 for 92 Forever characters of every mana class, levels 10 to 60.
//! `mana_regen` is mana per 5 seconds out of casting, rounded down; on the 47 characters whose
//! `mana_regen_combat` reads 0 (no MP5 at all) it is Spirit's regeneration alone, and all 47 fit:
//!
//! - up to 50 Spirit, a quarter of Spirit a second, in every class (Priest 37 Spirit reads 46,
//!   Warlock 34 reads 42, Hunter 30 reads 37, Paladin 38 reads 47, Druid 49 reads 61, Shaman 40
//!   reads 50);
//! - above 50 Spirit, 6.25 and an eighth of Spirit a second, in every class (Hunter 111 Spirit
//!   reads 100, Paladin 90 reads 87, Druid 129 reads 111, Warlock 170 reads 137,
//!   Mage 183 reads 145). The reference's 7.5 and a tenth for Hunters, Paladins, Druids and
//!   Warlocks gives 93, 82, 102 and 122 there, and fits one of the 47.
//!
//! The two meet at 12.5 a second at 50 Spirit. The Go reference keeps its own rule.

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

/// Profile API readings on characters with no MP5: class, Spirit, `mana_regen` (per 5 s, rounded
/// down).
const READINGS: [(&str, f64, f64); 16] = [
    ("Priest", 37.0, 46.0),
    ("Warlock", 34.0, 42.0),
    ("Hunter", 30.0, 37.0),
    ("Paladin", 38.0, 47.0),
    ("Druid", 49.0, 61.0),
    ("Shaman", 40.0, 50.0),
    ("Druid", 50.0, 62.0),
    ("Priest", 56.0, 66.0),
    ("Paladin", 58.0, 67.0),
    ("Hunter", 73.0, 76.0),
    ("Paladin", 90.0, 87.0),
    ("Hunter", 111.0, 100.0),
    ("Druid", 121.0, 106.0),
    ("Druid", 129.0, 111.0),
    ("Warlock", 170.0, 137.0),
    ("Mage", 183.0, 145.0),
];

fn forever_rule(spirit: f64) -> f64 {
    if spirit < 50.0 {
        spirit / 4.0
    } else {
        6.25 + spirit / 8.0
    }
}

fn request(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(50);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    request
}

fn prepare(path: &str, rules: Rules) -> Value {
    prepare_json_with(request(path).to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{path}: {err:?}"))
}

/// The prepared player's Spirit and the mana a second its Spirit gives.
fn spirit_regen(prepared: &Value) -> (f64, f64) {
    let player = &prepared["player"];
    (
        player["stats"]["Spirit"].as_f64().unwrap(),
        player["mana"]["spirit_regen_per_second"].as_f64().unwrap(),
    )
}

#[test]
fn the_profile_readings_follow_the_quarter_below_50_and_the_eighth_above() {
    for (class, spirit, per_five) in READINGS {
        let rule = 5.0 * forever_rule(spirit);
        assert!(
            per_five <= rule && rule < per_five + 1.0,
            "{class} at {spirit} Spirit reads {per_five}, the rule gives {rule}"
        );
    }
    // The reference's rule misses every reading of the four classes it gives 7.5 and a tenth.
    for (class, spirit, per_five) in READINGS {
        if ["Hunter", "Paladin", "Druid", "Warlock"].contains(&class) && spirit != 50.0 {
            let reference = 5.0 * (7.5 + spirit / 10.0);
            assert!(
                !(per_five <= reference && reference < per_five + 1.0),
                "{class} at {spirit} Spirit also fits the reference's rule"
            );
        }
    }
}

const ABOVE_50: [&str; 4] = [
    "fixtures/mage/prepared-v2/production-marksmanship-hunter.request.json",
    "fixtures/levels/affliction-warlock-L30.request.json",
    "fixtures/levels/balance-druid-L30.request.json",
    "fixtures/levels/retribution-paladin-L30.request.json",
];

#[test]
fn every_forever_class_regenerates_six_and_a_quarter_and_an_eighth_above_50_spirit() {
    for path in ABOVE_50 {
        let (spirit, regen) = spirit_regen(&prepare(path, Rules::Forever));
        assert!(spirit > 50.0, "{path}: {spirit} Spirit");
        assert_eq!(regen, spirit.mul_add(1.0 / 8.0, 6.25), "{path}");
    }
}

#[test]
fn a_forever_character_under_50_spirit_regenerates_a_quarter_of_it() {
    let path = "fixtures/levels/feral-druid-L30.request.json";
    let (spirit, regen) = spirit_regen(&prepare(path, Rules::Forever));
    assert!(spirit > 0.0 && spirit < 50.0, "{spirit} Spirit");
    assert_eq!(regen, spirit / 4.0);
}

#[test]
fn the_reference_keeps_seven_and_a_half_and_a_tenth_for_the_other_classes() {
    let path = "fixtures/mage/prepared-v2/production-marksmanship-hunter.request.json";
    let (spirit, regen) = spirit_regen(&prepare(path, Rules::GoReference));
    assert_eq!(regen, spirit.mul_add(1.0 / 10.0, 7.5));
}
