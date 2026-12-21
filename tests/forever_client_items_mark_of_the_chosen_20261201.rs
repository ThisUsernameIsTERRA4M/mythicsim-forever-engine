//! Mark of the Chosen (17774) under Forever's rules: "Equip: Has a 2% chance when struck in combat
//! of increasing all stats by 21 for 1min." The trigger row (21969) states a ProcChance of 2, a
//! ProcCategoryRecovery of 120000 ms (live client 1.60.1.71139, SpellAuraOptions 132914) and a
//! ProcTypeMask of 172712, the melee, ranged and harmful taken bits beside TAKE_HELPFUL_SPELL,
//! which no fight produces. The buff (21970) gives 21 to every stat for 60 sec.
//!
//! The tests dress the production Protection Warrior, who tanks the target, and the DPS Warrior of
//! `fixtures/forever-gaps`, whom no target attacks, with the trinket in the first trinket slot.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

#[path = "support/warrior_trees_20261104.rs"]
mod warrior_trees_20261104;

const TRINKET: usize = 12;

/// The armor slots the tests fill, emptied first so a difference is the items' alone.
const ARMOR_SLOTS: [usize; 1] = [TRINKET];

fn read(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn dress(request: &mut Value, items: &[(usize, i64)]) {
    request["simOptions"]["iterations"] = json!(50);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    let player = &mut request["raid"]["parties"][0]["players"][0];
    let equipment = player["equipment"]["items"].as_array_mut().unwrap();
    equipment.resize(17, json!({}));
    for slot in ARMOR_SLOTS {
        equipment[slot] = json!({});
    }
    for &(slot, id) in items {
        equipment[slot] = json!({ "id": id });
    }
}

/// The production Protection Warrior, who tanks the target with a shield (index 13 of its list,
/// which preparation places by type) and has no mana bar.
fn tank_warrior(items: &[(usize, i64)]) -> Value {
    let mut request = read(
        "fixtures/mage/prepared-v2/protection-warrior-blood-craze-ephemeral-power.request.json",
    );
    warrior_trees_20261104::forever_request(&mut request);
    dress(&mut request, items);
    request
}

/// The DPS Warrior of the Pummel request, whom no target attacks.
fn dps_warrior(items: &[(usize, i64)]) -> Value {
    let mut request = read("fixtures/forever-gaps/dps-warrior-pummel.request.json");
    warrior_trees_20261104::forever_request(&mut request);
    request["raid"]["buffs"] = json!({});
    request["raid"]["parties"][0]["buffs"] = json!({});
    request["raid"]["parties"][0]["players"][0]["buffs"] = json!({});
    // The Goblin Sapper Charge's hit on its thrower is the one hit a DPS character takes, and the
    // row's spell damage bit hears it; the fixture throws none here.
    request["raid"]["parties"][0]["players"][0]["consumables"]["goblinSapper"] = json!(false);
    dress(&mut request, items);
    request
}

fn prepare(request: &Value) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err}"))
}

/// Prepared, through the gate and run: the prepared input and the player's metrics.
fn run(request: &Value) -> (Value, Value) {
    let value = prepare(request);
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    let player = result["raidMetrics"]["parties"][0]["players"][0].clone();
    assert!(player["dps"]["avg"].as_f64().unwrap() > 0.0);
    // The blocks the target's swings met, over every iteration.
    let blocks: f64 = result["encounterMetrics"]["targets"][0]["actions"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|action| action["targets"].as_array().unwrap())
        .map(|target| target["blocks"].as_f64().unwrap_or(0.0))
        .sum();
    let mut player = player;
    player["blocksTaken"] = json!(blocks);
    (value, player)
}

fn effects<'a>(prepared: &'a Value, kind: &str) -> Vec<&'a Value> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|effect| effect["kind"] == kind)
        .collect()
}

/// The effect of a kind a trigger aura owns.
fn effect_of<'a>(prepared: &'a Value, kind: &str, aura: &str) -> &'a Value {
    effects(prepared, kind)
        .into_iter()
        .find(|effect| effect["trigger_aura"] == aura)
        .unwrap_or_else(|| panic!("no {kind} of {aura}"))
}

fn inert(prepared: &Value, aura: &str) -> bool {
    effects(prepared, "inert_listener")
        .iter()
        .any(|effect| effect["aura"] == aura)
}

fn aura_metrics(player: &Value, id: i64) -> Option<&Value> {
    player["auras"]
        .as_array()
        .unwrap()
        .iter()
        .find(|aura| aura["id"]["spellId"].as_i64() == Some(id))
}

fn has_aura(prepared: &Value, label: &str) -> bool {
    prepared["player"]["auras"]
        .as_array()
        .unwrap()
        .iter()
        .any(|aura| aura["label"] == label)
}

const MARK_OF_THE_CHOSEN: i64 = 17774;
const MARK_BUFF: i64 = 21970;
const LABEL: &str = "Mark of the Chosen";

fn with_iterations(mut request: Value, iterations: u64) -> Value {
    request["simOptions"]["iterations"] = json!(iterations);
    request
}

#[test]
fn the_mark_is_a_two_percent_struck_stat_proc_with_a_two_minute_recovery() {
    let (prepared, _) = run(&tank_warrior(&[(TRINKET, MARK_OF_THE_CHOSEN)]));
    let proc = effect_of(&prepared, "spell_data_stat_proc", LABEL);
    assert_eq!(proc["aura"], "Mark of the Chosen Proc");
    assert_eq!(proc["struck"], true);
    assert_eq!(proc["landed_only"], true);
    assert_eq!(proc["require_damage"], true);
    assert_eq!(proc["proc_chance"], 0.02);
    let auras = prepared["player"]["auras"].as_array().unwrap();
    let trigger = auras.iter().find(|aura| aura["label"] == LABEL).unwrap();
    assert_eq!(
        trigger["icd"]["duration_ns"], 120_000_000_000_i64,
        "{trigger}"
    );
    let buff = auras
        .iter()
        .find(|aura| aura["label"] == "Mark of the Chosen Proc")
        .expect("the buff");
    assert_eq!(buff["duration_ns"], 60_000_000_000_i64);
}

/// Each stat is 21 higher while the buff is up: the stat auras carry one bit for it, whose
/// combination holds every stat.
#[test]
fn the_mark_gives_twenty_one_to_every_stat_while_up() {
    let (prepared, player) = run(&with_iterations(
        tank_warrior(&[(TRINKET, MARK_OF_THE_CHOSEN)]),
        2000,
    ));
    let stat_auras = effects(&prepared, "stat_auras")[0];
    let position = stat_auras["auras"]
        .as_array()
        .unwrap()
        .iter()
        .position(|label| label == "Mark of the Chosen Proc")
        .expect("a stat aura");
    let combos = stat_auras["combos"].as_array().unwrap();
    let base = &combos[0];
    let up = combos
        .iter()
        .enumerate()
        .find(|(index, _)| index & (1 << position) != 0 && index & !(1 << position) == 0)
        .map(|(_, combo)| combo)
        .expect("the combination of the buff alone");
    // Intellect and Spirit move by the 21 and the multipliers on it; Strength and Stamina are
    // carried by the attack power and the health they give.
    for stat in ["Intellect", "Spirit"] {
        let gain = up[stat].as_f64().unwrap() - base[stat].as_f64().unwrap();
        assert!((21.0..=30.0).contains(&gain), "{stat} {gain}");
    }
    for stat in ["AttackPower", "Health"] {
        assert!(
            up[stat].as_f64().unwrap() > base[stat].as_f64().unwrap(),
            "{stat}"
        );
    }
    // Over 2000 fights of 105 to 135 sec the struck rolls land the buff, at most once every 2 min.
    let metrics = aura_metrics(&player, MARK_BUFF).expect("the buff's metrics");
    let procs = metrics["procsAvg"].as_f64().unwrap();
    assert!(procs > 0.0 && procs <= 1.0, "{procs}");
}

/// A landed hit taken rolls 2%: a fight of a few hundred swings procs in about a third of fights
/// before the recovery, and at most once in a fight shorter than the recovery plus a minute.
#[test]
fn the_mark_procs_at_about_two_percent_per_hit_within_the_recovery() {
    let (_, player) = run(&with_iterations(
        tank_warrior(&[(TRINKET, MARK_OF_THE_CHOSEN)]),
        4000,
    ));
    let metrics = aura_metrics(&player, MARK_BUFF).expect("the buff's metrics");
    let procs = metrics["procsAvg"].as_f64().unwrap();
    // 120 sec at a 2 sec swing is about 60 hits, fewer the ones that miss: 1 - 0.98^50 is 0.64.
    assert!((0.3..=0.8).contains(&procs), "{procs}");
    assert!(metrics["uptimeSecondsAvg"].as_f64().unwrap() > 0.0);
}

/// A character no target attacks (and who throws no Goblin Sapper Charge) is never struck: the
/// listener is inert and the buff never goes up. With a charge thrown, its hit on the thrower is
/// the one hit the row's spell damage bit hears.
#[test]
fn the_mark_is_inert_where_nothing_strikes() {
    let (prepared, player) = run(&dps_warrior(&[(TRINKET, MARK_OF_THE_CHOSEN)]));
    assert!(inert(&prepared, LABEL));
    assert!(effects(&prepared, "spell_data_stat_proc").is_empty());
    let procs =
        aura_metrics(&player, MARK_BUFF).map_or(0.0, |m| m["procsAvg"].as_f64().unwrap_or(0.0));
    assert_eq!(procs, 0.0);
}

/// The reference's rules know the item and register no proc for it, as before.
#[test]
fn the_reference_rules_still_register_nothing_for_the_mark() {
    let request = tank_warrior(&[(TRINKET, MARK_OF_THE_CHOSEN)]);
    let value = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::GoReference)
        .unwrap_or_else(|err| panic!("{err}"));
    assert!(!has_aura(&value, LABEL));
    assert!(effects(&value, "spell_data_stat_proc").is_empty());
}
