//! Forever's weapon oils for healers, from the client's enchant rows (wago.tools product wowf,
//! SpellEffect at client 1.60.1.71139):
//!
//! - Wizard Oil (use spell 25121, item 20750) applies enchant 2627, whose spell 25111 holds aura 13
//!   (damage done, schools 126) and aura 135 (healing done, schools 126) at 24 each: "increases
//!   spell damage and healing by up to 24". The Go reference adds the spell damage alone.
//! - Lesser Mana Oil (use spell 25120, item 20747) applies enchant 2625, whose spell 25115 holds
//!   aura 85 (mana every 5 seconds) at 10 and aura 135 at 20. The Go reference does not know it.
//!
//! Brilliant Wizard Oil and Brilliant Mana Oil need the Zandalar Tribe, which Forever does not
//! offer yet; their recipes are the only way to make them.

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

const PRIEST: &str = "tests/classes/priest/prepare/mixed-build.request.json";

fn prepare(imbue: Option<i32>, rules: Rules) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(PRIEST);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(10);
    if let Some(id) = imbue {
        request["raid"]["parties"][0]["players"][0]["consumables"] = json!({ "mhImbueId": id });
    }
    prepare_json_with(request.to_string().as_bytes(), "rust", rules).unwrap()
}

fn stat(prepared: &Value, name: &str) -> f64 {
    prepared["player"]["stats"][name].as_f64().unwrap_or(0.0)
}

fn gain(imbue: i32, rules: Rules, name: &str) -> f64 {
    stat(&prepare(Some(imbue), rules), name) - stat(&prepare(None, rules), name)
}

/// `gain` against `want`, to the rounding of the stat sheet's sums.
fn assert_gain(imbue: i32, rules: Rules, name: &str, want: f64) {
    let got = gain(imbue, rules, name);
    assert!(
        (got - want).abs() < 1e-9,
        "{imbue} {name}: {got}, want {want}"
    );
}

#[test]
fn lesser_wizard_oil_gives_16_spell_damage_and_healing_in_forever() {
    for id in [25119, 20746, 287979] {
        assert_gain(id, Rules::Forever, "SpellDamage", 16.0);
        assert_gain(id, Rules::Forever, "HealingPower", 16.0);
        assert_gain(id, Rules::Forever, "MP5", 0.0);
        assert_gain(id, Rules::GoReference, "SpellDamage", 0.0);
        assert_gain(id, Rules::GoReference, "HealingPower", 0.0);
    }
}

#[test]
fn wizard_oil_raises_spell_damage_and_healing_by_24() {
    assert_gain(25121, Rules::Forever, "SpellDamage", 24.0);
    assert_gain(25121, Rules::Forever, "HealingPower", 24.0);
}

#[test]
fn lesser_mana_oil_gives_10_mana_every_5_seconds_and_20_healing() {
    for id in [25120, 20747] {
        assert_gain(id, Rules::Forever, "HealingPower", 20.0);
        assert_gain(id, Rules::Forever, "MP5", 10.0);
        assert_gain(id, Rules::Forever, "SpellDamage", 0.0);
    }
}

#[test]
fn minor_mana_oil_adds_its_healing_and_mp5_in_forever() {
    for id in [25118, 20745] {
        assert_gain(id, Rules::Forever, "HealingPower", 10.0);
        assert_gain(id, Rules::Forever, "MP5", 5.0);
        assert_gain(id, Rules::Forever, "SpellDamage", 0.0);
        assert_gain(id, Rules::GoReference, "HealingPower", 0.0);
        assert_gain(id, Rules::GoReference, "MP5", 0.0);
    }
}

#[test]
fn the_go_reference_keeps_its_own_oils() {
    assert_gain(25121, Rules::GoReference, "SpellDamage", 24.0);
    assert_gain(25121, Rules::GoReference, "HealingPower", 0.0);
    assert_gain(25120, Rules::GoReference, "HealingPower", 0.0);
    assert_gain(25120, Rules::GoReference, "MP5", 0.0);
}
