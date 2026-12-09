//! Healing potions and the Major Healthstone under Forever's rules (9 December 2026). Since
//! `hellfire_health_floor` (1 December) Hellfire stops before a tick would kill the Warlock, so
//! a five target Hellfire rotation runs out of health; a Warlock asked to drink a healing potion
//! or use a Major Healthstone at half health to keep it going (WizardXeze, Discord, 4 December).
//! The sim listed only the picked potion and conjured item, refused a listed healthstone
//! ("conjured 9421 restores ResourceTypeHealth") and drank a healing potion for nothing.
//!
//! Forever's amounts: the client's SpellEffect rows (1.60.1.71346) for the potions, with the
//! 1 December hotfix's +25% ("Health granted by bandages, food, and healing potions ... increased
//! by 25%"), as the Wowhead Forever tooltips print them (Major Healing Potion "Restores 1313 to
//! 2188 health"); the Major Healthstone is the tooltip's "Instantly restores 1800 life". A potion
//! shares the potion category's 2 minute cooldown, the healthstone the conjured category's with
//! the Demonic Rune. The reference keeps Go's behaviour.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const DEMONOLOGY_AOE: &str =
    "fixtures/forever-gaps/demonology-warlock-aoe-board-20261203.request.json";

const MAJOR_HEALTHSTONE: i64 = 9421;
const MAJOR_HEALING_POTION: i64 = 13446;
const SUPERIOR_HEALING_POTION: i64 = 3928;
const MAJOR_MANA_POTION: i64 = 13444;
const DEMONIC_RUNE: i64 = 12662;
const HELLFIRE: i64 = 11684;

/// The five target Demonology board request, `duration` seconds, with a line that uses each of
/// `items` at 40% health or less ahead of the preset's lines.
fn request(items: &[i64], iterations: i64, duration: i64) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(DEMONOLOGY_AOE);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(iterations);
    request["encounter"]["duration"] = json!(duration);
    let list = request["raid"]["parties"][0]["players"][0]["rotation"]["priorityList"]
        .as_array_mut()
        .unwrap();
    for (index, item) in items.iter().enumerate() {
        list.insert(
            index,
            json!({"action": {
                "castSpell": {"spellId": {"itemId": item}},
                "condition": {"cmp": {
                    "op": "OpLe",
                    "lhs": {"currentHealthPercent": {}},
                    "rhs": {"const": {"val": "40%"}},
                }},
            }}),
        );
    }
    request
}

fn prepared(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"))
}

fn effect(prepared: &Value, item: i64) -> Option<&Value> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["item_id"] == item)
}

/// The simulated player.
fn simulate(value: &Value) -> Value {
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    result["raidMetrics"]["parties"][0]["players"][0].clone()
}

/// Casts a fight of the action whose id has `key` equal to `id`.
fn casts(player: &Value, key: &str, id: i64, iterations: f64) -> f64 {
    let total: f64 = player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"][key] == id)
        .flat_map(|action| action["targets"].as_array().unwrap().iter())
        .map(|target| target["casts"].as_f64().unwrap_or(0.0))
        .sum();
    total / iterations
}

/// Health an item gave a fight, and how often it gave it.
fn health_from(player: &Value, item: i64, iterations: f64) -> (f64, f64) {
    player["resources"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|resource| {
            resource["id"]["itemId"] == item && resource["type"] == "ResourceTypeHealth"
        })
        .map(|resource| {
            (
                resource["gain"].as_f64().unwrap_or(0.0) / iterations,
                resource["events"].as_f64().unwrap_or(0.0) / iterations,
            )
        })
        .fold((0.0, 0.0), |(gain, events), (g, e)| (gain + g, events + e))
}

#[test]
fn a_rotation_names_the_heals_and_forever_restores_its_amounts() {
    let value = prepared(
        &request(
            &[
                MAJOR_HEALTHSTONE,
                MAJOR_HEALING_POTION,
                SUPERIOR_HEALING_POTION,
            ],
            1,
            60,
        ),
        Rules::Forever,
    );
    let gains = |item| effect(&value, item).expect("the heal's effect")["gains"].clone();
    assert_eq!(
        effect(&value, MAJOR_HEALTHSTONE).unwrap()["kind"],
        "potion_resource"
    );
    // A healthstone is not a potion: the alchemist's stone does not raise it.
    assert_eq!(
        effect(&value, MAJOR_HEALTHSTONE).unwrap()["stone_multiplier"],
        1.0
    );
    assert_eq!(
        gains(MAJOR_HEALTHSTONE),
        json!([{"resource": "ResourceTypeHealth", "min": 1800.0, "spread": 0.0}])
    );
    // 1313 to 2188 and 875 to 1125, the Wowhead Forever tooltips.
    assert_eq!(
        gains(MAJOR_HEALING_POTION),
        json!([{"resource": "ResourceTypeHealth", "min": 1312.5, "spread": 875.0}])
    );
    assert_eq!(
        gains(SUPERIOR_HEALING_POTION),
        json!([{"resource": "ResourceTypeHealth", "min": 875.0, "spread": 250.0}])
    );
}

#[test]
fn a_listed_healthstone_is_no_longer_refused() {
    let mut request = request(&[], 1, 60);
    request["raid"]["parties"][0]["players"][0]["consumables"]["conjuredItems"] =
        json!([DEMONIC_RUNE, MAJOR_HEALTHSTONE]);
    let value = prepared(&request, Rules::Forever);
    assert!(effect(&value, MAJOR_HEALTHSTONE).is_some());
}

#[test]
fn the_heals_keep_hellfire_going_and_share_their_cooldowns() {
    let iterations = 20.0;
    let without = simulate(&prepared(&request(&[], 20, 300), Rules::Forever));
    let with = simulate(&prepared(
        &request(&[MAJOR_HEALTHSTONE, MAJOR_HEALING_POTION], 20, 300),
        Rules::Forever,
    ));

    // A 300 second fight fits three uses of a 2 minute cooldown.
    let stones = casts(&with, "itemId", MAJOR_HEALTHSTONE, iterations);
    let runes = casts(&with, "itemId", DEMONIC_RUNE, iterations);
    assert!(stones > 0.0, "{stones}");
    assert!(
        stones + runes <= 3.0,
        "healthstone {stones} and rune {runes} share a cooldown"
    );
    let healing = casts(&with, "itemId", MAJOR_HEALING_POTION, iterations);
    let mana = casts(&with, "itemId", MAJOR_MANA_POTION, iterations);
    assert!(healing > 0.0, "{healing}");
    assert!(
        healing + mana <= 3.0,
        "healing {healing} and mana {mana} potions share one"
    );

    let (stone_health, stone_uses) = health_from(&with, MAJOR_HEALTHSTONE, iterations);
    assert!(
        (stone_health - 1800.0 * stone_uses).abs() < 1e-6,
        "{stone_health} {stone_uses}"
    );
    let (potion_health, potion_uses) = health_from(&with, MAJOR_HEALING_POTION, iterations);
    assert!(potion_health >= 1312.5 * potion_uses && potion_health <= 2187.5 * potion_uses);

    // The health they give keeps Hellfire channelling for longer.
    let before = casts(&without, "spellId", HELLFIRE, iterations);
    let after = casts(&with, "spellId", HELLFIRE, iterations);
    assert!(after > before + 1.0, "Hellfire {before} -> {after}");
}

#[test]
fn the_reference_drinks_a_healing_potion_for_nothing() {
    let value = prepared(&request(&[MAJOR_HEALING_POTION], 1, 60), Rules::GoReference);
    // Not named in the request's lists, the reference registers no potion for the line.
    assert!(effect(&value, MAJOR_HEALING_POTION).is_none());
    let mut listed = request(&[MAJOR_HEALING_POTION], 1, 60);
    listed["raid"]["parties"][0]["players"][0]["consumables"]["potions"] =
        json!([MAJOR_MANA_POTION, MAJOR_HEALING_POTION]);
    let value = prepared(&listed, Rules::GoReference);
    assert_eq!(
        effect(&value, MAJOR_HEALING_POTION).unwrap()["gains"],
        json!([])
    );
}
