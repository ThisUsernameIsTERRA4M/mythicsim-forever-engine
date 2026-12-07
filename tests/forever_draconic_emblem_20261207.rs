//! Draconic Infused Emblem (22268) under Forever's rules rolls the chance public logs measure:
//! its tooltip reads "Equip: Chance on harmful spellcast to increase your spell damage and healing
//! by up to 35 for 10 sec" and states none, and the client's row of the trigger (1318931) holds
//! `ProcChance` 100 with the "always" source, which the reference's rules roll on every harmful
//! cast, so the 10 sec buff (1318930) never dropped. A player reported the buff as up all fight
//! (MythicSim's Discord, 7 December 2026). In the 198 newest dungeon reports listed on
//! forever.warcraftlogs.com that day (client 1.60.1.71309) 108 players wore it: the buff ran out
//! 10 sec after its last proc 3,304 times, and the 24 casters with the most procs rolled 2,982 in
//! 24,958 harmful casts, 0.119 (0.105 for the two who cast almost no area spells; reports
//! FyBKdgW2Z8Vqhz6N and TKajQ9cgRNPk1DBZ).
//!
//! The tests dress the Elemental Shaman of `fixtures/forever-gaps/elemental-shaman-the-elements`
//! in place of its second trinket.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const EMBLEM: i64 = 22268;
/// The emblem's buff, 35 spell damage and healing for 10 sec.
const BUFF: i64 = 1_318_930;
/// The fixture's second trinket (Burst of Knowledge 11832).
const TRINKET: usize = 13;

fn shaman(trinket: Value) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/forever-gaps/elemental-shaman-the-elements.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let player = &mut request["raid"]["parties"][0]["players"][0];
    player["consumables"] = json!({});
    let equipment = player["equipment"]["items"].as_array_mut().unwrap();
    equipment.resize(17, json!({}));
    equipment[TRINKET] = trinket;
    request
}

fn prepared(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"))
}

/// The chance of the emblem's stat proc effect.
fn emblem_chance(prepared: &Value) -> f64 {
    let chances: Vec<f64> = prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|effect| {
            effect["kind"] == "spell_data_stat_proc"
                && effect["trigger_aura"] == "Draconic Infused Emblem"
        })
        .map(|effect| effect["proc_chance"].as_f64().unwrap())
        .collect();
    assert_eq!(chances.len(), 1, "{chances:?}");
    chances[0]
}

/// The share of the fight the emblem's buff is up under Forever's rules.
fn buff_uptime(request: &Value) -> f64 {
    let prepared: PreparedV2 = serde_json::from_value(prepared(request, Rules::Forever)).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    let seconds = result["raidMetrics"]["parties"][0]["players"][0]["auras"]
        .as_array()
        .unwrap()
        .iter()
        .find(|aura| aura["id"]["spellId"] == BUFF)
        .and_then(|aura| aura["uptimeSecondsAvg"].as_f64())
        .unwrap_or(0.0);
    seconds / result["avgIterationDuration"].as_f64().unwrap()
}

#[test]
fn forever_rolls_ten_percent_a_cast() {
    let request = shaman(json!({ "id": EMBLEM }));
    assert_eq!(emblem_chance(&prepared(&request, Rules::Forever)), 0.10);
}

#[test]
fn the_reference_keeps_the_rows_every_cast() {
    let request = shaman(json!({ "id": EMBLEM }));
    assert_eq!(emblem_chance(&prepared(&request, Rules::GoReference)), 1.0);
}

/// The emblem prepares, passes the gate and runs, and its buff comes and goes as the logs show:
/// rolled on every cast it was up from the first cast to the end.
#[test]
fn the_buff_is_up_part_of_the_fight() {
    let mut request = shaman(json!({ "id": EMBLEM }));
    request["simOptions"]["iterations"] = json!(200);
    let uptime = buff_uptime(&request);
    assert!(uptime > 0.15 && uptime < 0.75, "uptime {uptime}");
}
