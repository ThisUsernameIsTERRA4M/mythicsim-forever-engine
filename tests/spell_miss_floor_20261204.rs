//! A spell has no least chance to miss under Forever's rules (4 December 2026). The reference
//! keeps Go's 1% (`SpellChanceToMiss`), so 16% hit capped a level 63 boss where the game needs
//! 17% (a Mage asked on Discord, Naschpitz). On 399 public dungeon reports
//! (forever.warcraftlogs.com) level 60 casters' damage spells missed none of 7,360 casts on mobs
//! 4 or more levels below them and 0.15% of 20,398 at their own level; the Imp's Firebolt missed
//! 2 of 1,660 at its own level (docs/mechanics.md).

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const FROST_MAGE: &str = "fixtures/level-gap/frost-mage.request.json";

fn request(iterations: i64) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FROST_MAGE);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(iterations);
    request["encounter"]["duration"] = json!(120);
    request
}

fn prepared(rules: Rules) -> Value {
    prepare_json_with(request(200).to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"))
}

/// The player's casts and misses over every damage spell and target.
fn casts_and_misses(value: &Value) -> (f64, f64) {
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    let player = &result["raidMetrics"]["parties"][0]["players"][0];
    let mut casts = 0.0;
    let mut misses = 0.0;
    for action in player["actions"].as_array().unwrap() {
        for target in action["targets"].as_array().unwrap() {
            casts += target["casts"].as_f64().unwrap_or(0.0);
            misses += target["misses"].as_f64().unwrap_or(0.0);
        }
    }
    (casts, misses)
}

#[test]
fn forever_preparation_gives_the_player_no_spell_miss_floor() {
    let value = prepared(Rules::Forever);
    assert_eq!(
        value["player"]["attack_table"]["spell_miss_floor"],
        json!(0.0)
    );
}

/// A prepared unit without `spell_miss_floor`, as the reference's preparation writes it, keeps
/// Go's 1%, and a floor of 1% is left out when the contract is written back.
#[test]
fn a_table_without_the_field_keeps_the_one_percent_floor() {
    let mut value = prepared(Rules::Forever);
    value["player"]["attack_table"]
        .as_object_mut()
        .unwrap()
        .remove("spell_miss_floor");
    let prepared: PreparedV2 = serde_json::from_value(value).unwrap();
    assert_eq!(prepared.player.attack_table.spell_miss_floor, 0.01);
    let written = serde_json::to_value(&prepared.player.attack_table).unwrap();
    assert!(written.get("spell_miss_floor").is_none());
}

/// With no base miss, Forever's spells never miss and the reference's keep missing 1%.
#[test]
fn a_spell_with_no_miss_left_never_misses_under_forever() {
    let mut forever = prepared(Rules::Forever);
    forever["player"]["attack_table"]["base_spell_miss_chance"] = json!(0.0);
    let (casts, misses) = casts_and_misses(&forever);
    assert!(casts > 1_000.0, "{casts}");
    assert_eq!(misses, 0.0);

    let mut floored = forever.clone();
    floored["player"]["attack_table"]
        .as_object_mut()
        .unwrap()
        .remove("spell_miss_floor");
    let (casts, misses) = casts_and_misses(&floored);
    let rate = misses / casts;
    assert!((0.005..0.015).contains(&rate), "{misses} of {casts}");
}
