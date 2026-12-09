//! Juju Flurry, a MythicSim Rust-only consumable beyond the Go reference pin (item 12450, use
//! spell 16322: 3% melee attack speed for 20 sec on a 1 min item cooldown that no other item
//! shares, per the live client's rows on Wowhead Forever). No Go golden exists, so these tests pin
//! the rows' numbers: the character uses it at the pull and each time the cooldown is ready, it
//! speeds up melee swings and nothing else, and it moves no other cooldown.

use forever_engine::{contracts::prepared_v2::PreparedV2, prepare_json};
use serde_json::{json, Value};
use std::{fs, path::Path};

const ITEM: i64 = 12450;
const USE_SPELL: i64 = 16322;
const ITERATIONS: u64 = 20;
/// Mighty Rage Potion, which a Combat Rogue can drink: a potion with its own two minute cooldown.
const POTION: i64 = 13442;

fn load(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

/// A Combat Rogue request (melee, at the target) for a fixed fight of `seconds`, changed by
/// `edit` at the player. Its rotation starts with the line the references use for their item and
/// potion cooldowns, autocasting them when ready.
fn rogue(seconds: u64, edit: impl FnOnce(&mut Value)) -> Value {
    let mut request = load("tests/classes/rogue/prepare/combat-wound-poison.request.json");
    request["encounter"]["duration"] = json!(seconds);
    request["encounter"]["durationVariation"] = json!(0);
    request["simOptions"]["iterations"] = json!(ITERATIONS);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    let player = &mut request["raid"]["parties"][0]["players"][0];
    player["rotation"]["priorityList"]
        .as_array_mut()
        .unwrap()
        .insert(0, json!({ "action": { "autocastOtherCooldowns": {} } }));
    edit(player);
    crate::rogue_113483::forever_request(&mut request);
    request
}

fn prepare(request: &Value) -> Value {
    prepare_json(&serde_json::to_vec(request).unwrap(), "juju-flurry").unwrap()
}

fn simulate(request: &Value) -> (Value, Value) {
    let prepared = prepare(request);
    let typed: PreparedV2 = serde_json::from_value(prepared.clone()).unwrap();
    let report = forever_engine::simulate_prepared(&typed).unwrap();
    (prepared, report.result)
}

fn juju_on(player: &mut Value) {
    player["consumables"]["jujuFlurry"] = json!(true);
}

fn player(result: &Value) -> &Value {
    &result["raidMetrics"]["parties"][0]["players"][0]
}

fn action<'a>(result: &'a Value, id: &Value) -> Option<&'a Value> {
    player(result)["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|action| &action["id"] == id)
}

/// An action's casts over the run, every target summed.
fn casts(result: &Value, id: &Value) -> f64 {
    action(result, id).map_or(0.0, |action| {
        action["targets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|target| target["casts"].as_f64().unwrap_or(0.0))
            .sum()
    })
}

fn juju_effect(prepared: &Value) -> Option<&Value> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["item_id"] == ITEM)
}

/// The aura's seconds up in an average fight, or `None` when it never reports.
fn uptime(result: &Value) -> Option<f64> {
    player(result)["auras"]
        .as_array()
        .unwrap()
        .iter()
        .find(|aura| aura["id"] == json!({ "spellId": USE_SPELL }))
        .map(|aura| aura["uptimeSecondsAvg"].as_f64().unwrap())
}

/// The prepared use states the client rows: an item use on a 1 min cooldown of its own with no
/// shared timer, a 20 sec aura of spell 16322 that multiplies melee speed by 1.03 and leaves
/// ranged and cast speed alone, filed as a DPS major cooldown.
#[test]
fn the_prepared_use_states_the_client_rows() {
    let prepared = prepare(&rogue(120, juju_on));
    let effect = juju_effect(&prepared).expect("Juju Flurry is described");
    assert_eq!(effect["kind"], "speed_on_use");
    assert_eq!(effect["melee_multiplier"], 1.03);
    assert_eq!(effect["ranged_multiplier"], 1.0);
    assert_eq!(effect["cast_multiplier"], 1.0);
    let aura = prepared["player"]["auras"]
        .as_array()
        .unwrap()
        .iter()
        .find(|aura| aura["label"] == effect["aura"])
        .expect("the Juju Flurry aura");
    assert_eq!(aura["action_id"]["spell_id"], USE_SPELL);
    assert_eq!(aura["duration_ns"], 20_000_000_000_i64);
    let spell = prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|spell| spell["action_id"]["item_id"] == ITEM)
        .expect("the item use");
    assert_eq!(spell["cd"]["duration_ns"], 60_000_000_000_i64);
    assert!(spell["shared_cd"].is_null(), "no category timer");
    let mcd = prepared["player"]["major_cooldowns"]
        .as_array()
        .unwrap()
        .iter()
        .find(|mcd| mcd["action_id"]["item_id"] == ITEM)
        .expect("a major cooldown");
    assert_eq!(mcd["type"], json!(["dps"]));
}

/// Used on cooldown from the pull: twice in a 120 second fight (0 and 60 sec, 40 sec up) and five
/// times in 300 seconds (100 sec up).
#[test]
fn it_is_used_at_the_pull_and_on_cooldown() {
    for (seconds, uses, up) in [(120, 2.0, 40.0), (300, 5.0, 100.0)] {
        let (_, result) = simulate(&rogue(seconds, juju_on));
        assert_eq!(
            casts(&result, &json!({ "itemId": ITEM })),
            uses * ITERATIONS as f64,
            "{seconds} sec"
        );
        let up_avg = uptime(&result).expect("the aura reports");
        assert!((up_avg - up).abs() < 1e-6, "{seconds} sec: {up_avg} sec up");
    }
}

/// The aura speeds up the rogue's swings: more main and off hand swings over the same fight, and
/// more damage.
#[test]
fn it_adds_melee_swings() {
    let (_, without) = simulate(&rogue(300, |_| {}));
    let (_, with) = simulate(&rogue(300, juju_on));
    for tag in [1, 2] {
        let id = json!({ "otherId": "OtherActionAttack", "tag": tag });
        let (before, after) = (casts(&without, &id), casts(&with, &id));
        assert!(before > 0.0, "auto attack tag {tag} is reported");
        // 100 of 300 seconds at 3% faster is about 1% more swings.
        let gain = after / before - 1.0;
        assert!(
            (0.005..0.02).contains(&gain),
            "tag {tag}: {before} -> {after}"
        );
    }
    let dps = |result: &Value| player(result)["dps"]["avg"].as_f64().unwrap();
    assert!(dps(&with) > dps(&without));
}

/// Without the field, or with it false, nothing is added.
#[test]
fn without_the_field_nothing_changes() {
    let without = rogue(120, |_| {});
    let explicit = rogue(120, |player| {
        player["consumables"]["jujuFlurry"] = json!(false);
    });
    assert_eq!(prepare(&without), prepare(&explicit));
    let (prepared, result) = simulate(&without);
    assert!(juju_effect(&prepared).is_none());
    assert!(action(&result, &json!({ "itemId": ITEM })).is_none());
    assert!(uptime(&result).is_none());
}

/// It shares no timer with the potions: a rogue that drinks a Mighty Rage Potion drinks it as
/// often with Juju Flurry beside it.
#[test]
fn it_leaves_the_potion_alone() {
    let with_potion = |juju: bool| {
        rogue(300, |player| {
            player["consumables"]["potId"] = json!(POTION);
            player["consumables"]["potions"] = json!([POTION]);
            if juju {
                juju_on(player);
            }
        })
    };
    let potion = json!({ "itemId": POTION });
    let (_, without) = simulate(&with_potion(false));
    let (_, with) = simulate(&with_potion(true));
    assert!(casts(&without, &potion) > 0.0, "the potion is drunk");
    assert_eq!(casts(&with, &potion), casts(&without, &potion));
    assert_eq!(
        casts(&with, &json!({ "itemId": ITEM })),
        5.0 * ITERATIONS as f64
    );
}

/// The row cannot be used while shapeshifted: a cat form Druid registers nothing for it.
#[test]
fn a_druid_in_a_form_does_not_use_it() {
    let mut request = load("tests/classes/druid/prepare/cat.request.json");
    let player = &mut request["raid"]["parties"][0]["players"][0];
    // A Feral build in hotfix push 113531's order, which Forever's rules read.
    player["talentsString"] = json!("-5500033212310212551-055");
    juju_on(player);
    let prepared = prepare(&request);
    assert!(juju_effect(&prepared).is_none());
    assert!(prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .all(|spell| spell["action_id"]["item_id"] != ITEM));
}
