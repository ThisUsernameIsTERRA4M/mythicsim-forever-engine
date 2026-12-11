use forever_engine::{prepare_json_with, simulate_prepared, Rules};
use serde_json::{json, Value};

/// Shadow Bolt spends mana so the rotation tries Life Tap repeatedly.
fn fight_log(level: i32, health: f64) -> String {
    let mut request: Value = serde_json::from_str(include_str!(
        "../../../fixtures/levels/affliction-warlock-L30.request.json"
    ))
    .unwrap();
    let player = &mut request["raid"]["parties"][0]["players"][0];
    if level == 60 {
        player.as_object_mut().unwrap().remove("characterSheet");
    }
    player["level"] = json!(level);
    player["talentsString"] = json!("");
    player["rotation"] = json!({"type": "TypeAPL", "priorityList": [
        {"action": {"castSpell": {"spellId": {"spellId": 11689}}, "condition": {
            "cmp": {"lhs": {"currentManaPercent": {}}, "op": "OpLt", "rhs": {"const": {"val": "95%"}}}
        }}},
        {"action": {"castSpell": {"spellId": {"spellId": 25307}}}}
    ]});
    request["simOptions"] =
        json!({"iterations": 1, "randomSeed": "271828", "debugFirstIteration": true});
    let mut prepared =
        prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    prepared["player"]["stats"]["Health"] = json!(health);
    let report = simulate_prepared(&serde_json::from_value(prepared).unwrap()).unwrap();
    report.result["logs"].as_str().unwrap().to_owned()
}

#[test]
fn levelling_life_tap_pays_health_for_each_mana_gain() {
    let log = fight_log(30, 300.0);
    assert!(log.contains("Spent 204.000 health from {OtherID: 9} (300.000 --> 96.000)"));
    assert_eq!(log.matches("Completed cast {SpellID: 1456}").count(), 1);
    assert_eq!(
        log.matches("Gained 204.000 mana from {SpellID: 1456}")
            .count(),
        1
    );
    assert!(!log.contains("covered by the raid"));
}

#[test]
fn levelling_life_tap_skips_a_cast_that_would_spend_the_last_health() {
    let log = fight_log(30, 204.0);
    assert!(
        log.contains("Spent 160.000 mana from {SpellID: 1106}"),
        "Shadow Bolt must spend mana"
    );
    assert!(!log.contains("Completed cast {SpellID: 1456}"));
    assert!(!log.contains("Gained 204.000 mana from {SpellID: 1456}"));
}

#[test]
fn raid_life_tap_keeps_assumed_healing_even_below_its_cost() {
    let log = fight_log(60, 300.0);
    assert!(log.contains("covered by the raid's healing (300.000 kept)"));
    assert!(log.matches("Completed cast {SpellID: 11689}").count() > 1);
}
