//! Seal of Righteousness and Seal of Fury damage triggers no weapon proc under Forever's rules
//! (5 December 2026). A Discord report asked why Shadow Oil was worth about 10% to Retribution:
//! the sim rolled the oil on every seal hit as well as every swing, about 2.5 times as often as
//! the game. Public Forever combat logs (dungeon zone 3000) show Shadow Oil's Shadow Bolt on
//! 14.2% of landed white swings (321 of 2,261, six Paladins), the same for Paladins with Seal of
//! Righteousness or Seal of Fury hits in those fights as for those without.

use forever_engine::{contracts::prepared_v2::PreparedV2, prepare_json, simulate_prepared};
use serde_json::{json, Value};
use std::{fs, path::Path};

/// The Retribution board's reference request on 5 December 2026, Shadow Oil on the main hand.
const REQUEST: &str = "fixtures/forever-gaps/retribution-paladin-shadow-oil-20261205.request.json";
const SHADOW_BOLT: i64 = 350026;
/// Seal of Righteousness rank 8's damage on hit and Seal of Fury's.
const SEAL_DAMAGE: [i64; 2] = [25713, 20418];

fn simulate() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REQUEST);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(60);
    request["simOptions"]["randomSeed"] = json!("1179753986");
    request["simOptions"]["debugFirstIteration"] = json!(false);
    let prepared = prepare_json(&serde_json::to_vec(&request).unwrap(), "seal-procs").unwrap();
    let typed: PreparedV2 = serde_json::from_value(prepared).unwrap();
    simulate_prepared(&typed).unwrap().result
}

fn sum(action: &Value, keys: &[&str]) -> f64 {
    action["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            keys.iter()
                .map(|k| t[*k].as_f64().unwrap_or(0.0))
                .sum::<f64>()
        })
        .sum()
}

#[test]
fn seal_damage_does_not_roll_shadow_oil() {
    let result = simulate();
    let actions = result["raidMetrics"]["parties"][0]["players"][0]["actions"]
        .as_array()
        .unwrap();
    let landed = ["hits", "crits", "glances"];
    let mut swings = 0.0;
    let mut seal_hits = 0.0;
    let mut bolts = 0.0;
    for action in actions {
        let id = &action["id"];
        if id["otherId"] == "OtherActionAttack" {
            swings += sum(action, &landed);
        } else if SEAL_DAMAGE.iter().any(|s| id["spellId"] == *s) {
            seal_hits += sum(action, &landed);
        } else if id["spellId"] == SHADOW_BOLT {
            bolts += sum(action, &["hits", "crits", "misses"]);
        }
    }
    assert!(
        seal_hits > swings,
        "the reference should hit with its seals: {seal_hits} seal hits, {swings} swings"
    );
    // 15% of the swings plus Holy Strike's few hits: about 17% of the swings. Before the fix
    // the seal hits rolled it too, about 42% of the swings.
    let per_swing = bolts / swings;
    assert!(
        (0.12..0.21).contains(&per_swing),
        "Shadow Oil fired {bolts} times on {swings} landed swings ({per_swing:.3} a swing)"
    );
}
