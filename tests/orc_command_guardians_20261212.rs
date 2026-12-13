//! The Orc racial Command raises a Hunter's tamed pet and not its guardians, under Forever's
//! rules.
//!
//! A Hunter's Command is 20576 (SkillLineAbility 59880: Orc, class mask 4). In client
//! 1.60.1.71346 (wago.tools, product wowf) its one effect, SpellEffect 697944, is aura 107 (flat
//! modifier) on all effect points (misc 8), base 5, class set 9 mask_0 0x2000000. In class set 9
//! that mask names one spell, the tamed pet's Tamed Pet Passive (DND) 8875, whose effect 687583
//! is aura 79 (damage done percent) on all schools (misc 127) at base 0. So Command lifts the
//! tamed pet's damage by 5% and leaves anything without that passive alone: a guardian such as
//! the Emerald Dragon Whelp that Dragon's Call summons deals what it dealt before.

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

const DRAGONS_CALL: i64 = 10847;
const BARBAROUS_BLADE: i64 = 18520;

fn request() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/mage/prepared-v2/production-beast-mastery-hunter.request.json");
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

/// The Beast Mastery fixture as an Orc holding Dragon's Call in place of its two-hander.
fn orc_with_dragons_call(racials: bool) -> Value {
    let mut request = request();
    let player = &mut request["raid"]["parties"][0]["players"][0];
    player["race"] = json!("RaceOrc");
    player["disableRacials"] = json!(!racials);
    let items = player["equipment"]["items"].as_array_mut().unwrap();
    let blade = items
        .iter_mut()
        .find(|item| item["id"] == BARBAROUS_BLADE)
        .expect("the fixture holds Barbarous Blade");
    *blade = json!({"id": DRAGONS_CALL});
    request
}

/// Each pet's name and damage dealt multiplier.
fn pets(request: &Value, rules: Rules) -> Vec<(String, f64)> {
    let prepared = prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"));
    prepared["pets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pet| {
            (
                pet["name"].as_str().unwrap().to_string(),
                pet["pseudo_stats"]["damage_dealt_multiplier"]
                    .as_f64()
                    .unwrap(),
            )
        })
        .collect()
}

#[test]
fn command_raises_the_tamed_pet_and_not_the_emerald_dragon_whelp() {
    let with = pets(&orc_with_dragons_call(true), Rules::Forever);
    let without = pets(&orc_with_dragons_call(false), Rules::Forever);
    assert_eq!(with.len(), 2, "{with:?}");
    assert_eq!(
        with.iter().map(|(name, _)| name).collect::<Vec<_>>(),
        without.iter().map(|(name, _)| name).collect::<Vec<_>>()
    );
    let whelp = with
        .iter()
        .position(|(name, _)| name == "Emerald Dragon Whelp")
        .expect("Dragon's Call brings its whelp");
    for (index, ((name, with), (_, base))) in with.iter().zip(&without).enumerate() {
        let expected = if index == whelp { 1.0 } else { 1.05 };
        assert!(
            (with / base - expected).abs() < 1e-12,
            "{name}: {with} vs {base}, expected x{expected}"
        );
    }
}

/// The Go reference has no Command, so neither pet moves there.
#[test]
fn the_reference_raises_neither() {
    assert_eq!(
        pets(&orc_with_dragons_call(true), Rules::GoReference),
        pets(&orc_with_dragons_call(false), Rules::GoReference)
    );
}
