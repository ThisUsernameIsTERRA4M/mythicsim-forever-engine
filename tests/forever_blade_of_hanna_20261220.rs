//! Blade of Hanna (2801). Client 1.60.1.71542 links ItemEffect 238936 to 1325535.
//! SpellAuraOptions 248749 caps Improving Form at 30 stacks. The swing counts come from
//! wowsims/forever EV-0322, builds 71139 through 71542, including 227 of 227 parries.
use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};

fn blade(rules: Rules) -> Value {
    let mut request: Value = serde_json::from_str(include_str!(
        "../fixtures/forever-gaps/arms-warrior-mocking-blow.request.json"
    ))
    .unwrap();
    let warrior = &mut request["raid"]["parties"][0]["players"][0];
    warrior["equipment"]["items"][12] = json!({"id": 2801});
    warrior["inFrontOfTarget"] = json!(true);
    warrior["talentsString"] = json!("");
    warrior["rotation"] = json!({"type":"TypeAPL","priorityList":[{"action":{"wait":{"duration":{"const":{"val":"1s"}}}}}]});
    request["simOptions"] = json!({"randomSeed": "42", "iterations": 1});
    prepare_json_with(request.to_string().as_bytes(), "rust", rules).unwrap()
}

fn metrics(value: Value) -> Value {
    let input: PreparedV2 = serde_json::from_value(value).unwrap();
    check_prepared(&input).unwrap();
    simulate_prepared(&input).unwrap().result["raidMetrics"]["parties"][0]["players"][0].clone()
}

fn counts(player: &Value) -> (u64, u64, u64, u64) {
    let mut swings = 0;
    let mut avoided = 0;
    for a in player["actions"].as_array().unwrap() {
        if a["id"]["otherId"] != "OtherActionAttack" {
            continue;
        }
        for t in a["targets"].as_array().unwrap() {
            swings += t["casts"].as_u64().unwrap_or(0);
            for field in ["misses", "dodges", "parries"] {
                avoided += t[field].as_u64().unwrap_or(0);
            }
        }
    }
    let procs = |id: i64| {
        player["auras"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["id"]["spellId"] == id)
            .and_then(|a| a["procsAvg"].as_f64())
            .unwrap_or_default() as u64
    };
    (swings, avoided, procs(1325509), procs(1325508))
}

#[test]
fn every_white_swing_counts_once_even_if_avoided() {
    let value = blade(Rules::Forever);
    let (swings, avoided, stacks, perfected) = counts(&metrics(value.clone()));
    assert!(avoided > 0 && swings >= 30);
    assert_eq!(stacks, swings);
    assert_eq!(perfected, swings / 30);
    let effect = value["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "blade_of_hanna")
        .unwrap();
    assert_eq!(effect["damage"], 490.0);
    for index in effect["trigger_spells"].as_array().unwrap() {
        let spell = &value["player"]["spells"][index.as_u64().unwrap() as usize];
        assert_eq!(spell["action_id"]["other_id"], "OtherActionAttack");
    }
}

#[test]
fn the_reference_still_requires_landed_hits() {
    let value = blade(Rules::GoReference);
    let effect = value["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["kind"] == "blade_of_hanna")
        .unwrap();
    assert!(effect.get("every_swing").is_none());
    let (swings, avoided, stacks, _) = counts(&metrics(value));
    assert!(avoided > 0);
    assert_eq!(stacks, swings - avoided);
}
