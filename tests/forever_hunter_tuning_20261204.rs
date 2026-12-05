//! Blizzard's WoW Forever Hunter tuning of 4 December 2026 ("Class Tuning Incoming - December
//! 4, 7"), live hotfix push 114597 on client 1.60.1.71139, under Forever's rules:
//!
//! - "Strider Kick now shares a cooldown with Aimed Shot and Multi-Shot." Its row joins their
//!   cooldown category 2 with an 8 sec category cooldown: after Strider Kick neither shot is
//!   ready for 8 sec, and after either shot Strider Kick waits the shot's 6 sec.
//! - "Damage on all ranks of Arcane Shot reduced by approximately 30%." Rank 8: 196 (was 280).
//!   The share of ranged attack power falls from 0.15 to 0.105 with it: one level 60 Hunter's
//!   188 normal hits (30 before, 158 after, 340 to 346 after on 1,364 ranged attack power).
//! - "Hunter's Mark now grants 90 Ranged Attack Power at max rank (was 143)."
//! - "Trueshot Aura now grants 90 Ranged Attack Power at max rank (was 100)."
//! - "Lone Wolf now increases damage done while the Hunter has no pet by 15% (was 20%)."
//! - "Volley now has a 30 second cooldown."
//! - "Summon Hawk damage reduced by approximately 25%." Rank 4's dive bomb: 81 (was 108) plus 4%
//!   of ranged attack power (was 5%).
//!
//! The fixtures are the live Hunter board requests of 3 and 4 December 2026.

use forever_engine::{
    contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::Value;
use std::{fs, path::Path};

fn request(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "fixtures/hunter-tuning-20261204/{name}.request.json"
    ));
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn prepare(request: &Value) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

fn effect<'a>(prepared: &'a Value, kind: &str) -> &'a Value {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == kind)
        .unwrap_or_else(|| panic!("no {kind} effect"))
}

/// The cast start times, in seconds, of each spell over the first fight of `seed`.
fn casts(mut request: Value, seed: u64, duration: f64, spells: &[i64]) -> Vec<(f64, i64)> {
    request["simOptions"]["iterations"] = 1.into();
    request["simOptions"]["randomSeed"] = seed.to_string().into();
    request["simOptions"]["debugFirstIteration"] = true.into();
    request["encounter"]["duration"] = duration.into();
    request["encounter"]["durationVariation"] = 0.into();
    let prepared: PreparedV2 = serde_json::from_value(prepare(&request)).unwrap();
    let report = simulate_prepared(&prepared).unwrap();
    let mut out = Vec::new();
    for line in report.result["logs"].as_str().unwrap().lines() {
        let Some(rest) = line
            .split_once("] Casting {SpellID: ")
            .map(|(_, rest)| rest)
        else {
            continue;
        };
        let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap();
        let id: i64 = rest[..digits].parse().unwrap();
        if !spells.contains(&id) {
            continue;
        }
        let time: f64 = line[1..line.find(']').unwrap()].parse().unwrap();
        out.push((time, id));
    }
    out
}

const STRIDER_KICK: i64 = 1317257;
const AIMED_SHOT: i64 = 20904;
const MULTI_SHOT: i64 = 2643;
const VOLLEY: i64 = 14295;

#[test]
fn arcane_shot_and_lone_wolf_take_the_live_rows() {
    let prepared = prepare(&request("marksmanship-hunter"));
    let arcane = effect(&prepared, "arcane_shot");
    assert_eq!(arcane["spell_id"], 14287);
    assert_eq!(arcane["base_damage"], 196.0);
    // 196 + 0.105 x 1,364 = 339 and 0.15 would give 401, against logged hits of 340 to 346.
    assert_eq!(arcane["rap_coefficient"], 0.105);
    // Marksmanship plays without a pet and takes Lone Wolf: 15% (was 20%).
    let multiplier = prepared["player"]["pseudo_stats"]["damage_dealt_multiplier"]
        .as_f64()
        .unwrap();
    assert!((multiplier - 1.15).abs() < 1e-12, "{multiplier}");
}

#[test]
fn summon_hawk_dives_for_81_and_four_percent_of_ranged_attack_power() {
    let prepared = prepare(&request("hunter-turret"));
    let hawk = effect(&prepared, "summon_hawk");
    assert_eq!(hawk["spell_id"], 1293527);
    assert_eq!(hawk["base_damage"], 81.0);
    assert!((hawk["attack_power_share"].as_f64().unwrap() - 0.04).abs() < 1e-12);
}

#[test]
fn hunters_mark_and_trueshot_aura_grant_ninety_ranged_attack_power() {
    let prepared = prepare(&request("hunter-turret")).to_string();
    // Hunter's Mark's exclusive priority is its amount.
    assert!(
        prepared.contains(r#"{"category":"HuntersMark","position":0,"priority":90.0"#),
        "Hunter's Mark at 90"
    );
    assert!(!prepared.contains(r#""priority":143.0"#));
    // The aura's stats as the fight takes them off when it fades.
    assert!(
        prepared
            .contains(r#""aura":"Trueshot Aura (External)","stats":{"RangedAttackPower":-90.0}"#),
        "Trueshot Aura at 90"
    );
}

/// Volley's casts in five seeded ten minute fights of the Beast Mastery turret board's rotation
/// against four enemies, where it channels Volley whenever it can: at least 30 sec apart, and as
/// often as that allows. (The board itself fights one enemy, so it never channels Volley.)
#[test]
fn volley_waits_thirty_seconds() {
    let mut request = request("hunter-turret");
    let target = request["encounter"]["targets"][0].clone();
    request["encounter"]["targets"] = vec![target; 4].into();
    for seed in 1..=5 {
        let volleys = casts(request.clone(), seed, 600.0, &[VOLLEY]);
        assert!(
            volleys.len() >= 10,
            "seed {seed}: {} Volleys",
            volleys.len()
        );
        for pair in volleys.windows(2) {
            let gap = pair[1].0 - pair[0].0;
            assert!(gap >= 29.995, "seed {seed}: Volleys {gap:.2} sec apart");
        }
    }
}

/// The weave Survival board casts Aimed Shot, Multi-Shot and Strider Kick. After Strider Kick
/// neither shot starts for 8 sec; after a shot Strider Kick waits at least 6 sec from that
/// shot's cast start (the cooldown runs from the cast's end, as it did for the pair).
#[test]
fn strider_kick_shares_the_aimed_shot_and_multi_shot_cooldown() {
    let mut kicks = 0;
    for seed in 1..=5 {
        let events = casts(
            request("survival-hunter"),
            seed,
            300.0,
            &[STRIDER_KICK, AIMED_SHOT, MULTI_SHOT],
        );
        for (i, &(time, id)) in events.iter().enumerate() {
            let Some(&(next, next_id)) = events.get(i + 1) else {
                continue;
            };
            let wait = if id == STRIDER_KICK { 8.0 } else { 6.0 };
            assert!(
                next - time >= wait - 0.005,
                "seed {seed}: {next_id} at {next:.2} after {id} at {time:.2}"
            );
            if id == STRIDER_KICK {
                kicks += 1;
            }
        }
    }
    assert!(kicks > 0, "the rotation still kicks");
}
