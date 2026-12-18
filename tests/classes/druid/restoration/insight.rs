//! Insight (8216) rolls once when the Druid applies the heal over time.

use super::{action_total, player, request_value, rotation_of, run_value};
use serde_json::{json, Value};

fn one_cast(spell: i64, seconds: i64) -> Value {
    let mut request = request_value("restoration-druid");
    let items = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap();
    items.insert(14, json!({"id":18491,"enchant":8216}));
    items.insert(15, json!({}));
    request["encounter"]["duration"] = json!(seconds);
    request["encounter"]["durationVariation"] = json!(0);
    rotation_of(&mut request)["priorityList"] = json!([
        {"action":{"castSpell":{"spellId":{"spellId":spell},"target":{"type":"Self"}},
            "condition":{"cmp":{"lhs":{"currentTime":{}},"op":"OpLt","rhs":{"const":{"val":"100ms"}}}}}},
        {"action":{"wait":{"duration":{"const":{"val":"250ms"}}}}}
    ]);
    request
}

fn insight(result: &Value) -> (f64, f64) {
    let buff = player(result)["auras"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["id"]["spellId"] == 1299796)
        .expect("Insight buff");
    (
        buff["procsAvg"].as_f64().unwrap_or_default(),
        buff["uptimeSecondsAvg"].as_f64().unwrap_or_default(),
    )
}

#[test]
fn insight_rolls_once_on_application_including_a_party_heal() {
    // A single 35% roll across 300 fixed seeds. Every proc starts one batch after
    // the cast completes. A tick, extra recipient or second roll would move these.
    for (spell, cast_time) in [
        (774, 0.0),
        (9841, 0.0),
        // The fixture takes five ranks of Naturalist.
        (408120, 2.5),
        (1238215, 2.5),
        (9858, 2.0),
    ] {
        let result = run_value(&one_cast(spell, 9));
        assert_eq!(action_total(&result, spell, "casts"), 300.0);
        let (rate, uptime) = insight(&result);
        assert!((0.26..0.44).contains(&rate), "spell {spell} rolled {rate}");
        assert!(
            (uptime / rate - (9.0 - cast_time - 0.01)).abs() < 1e-6,
            "spell {spell}"
        );
    }
}

#[test]
fn swiftmend_and_bloom_do_not_give_a_second_chance_at_insight() {
    let mut request = one_cast(9841, 21);
    rotation_of(&mut request)["priorityList"].as_array_mut().unwrap().insert(1, json!(
        {"action":{"castSpell":{"spellId":{"spellId":18562},"target":{"type":"Self"}},
            "condition":{"cmp":{"lhs":{"currentTime":{}},"op":"OpLt","rhs":{"const":{"val":"8s"}}}}}}
    ));
    let result = run_value(&request);
    assert_eq!(action_total(&result, 18562, "casts"), 300.0);
    assert_eq!(
        action_total(&result, 1328622, "hits") + action_total(&result, 1328622, "crits"),
        300.0
    );
    let (rate, uptime) = insight(&result);
    assert_eq!(rate, insight(&run_value(&one_cast(9841, 6))).0);
    assert!((uptime / rate - 10.0).abs() < 1e-6);
}

#[test]
fn reference_and_older_prepared_heals_keep_their_original_listener() {
    use forever_engine::{prepare_json_with, simulate_prepared, Rules};
    let mut request = one_cast(9841, 6);
    let mut old = prepare_json_with(
        &serde_json::to_vec(&request).unwrap(),
        "rust",
        Rules::Forever,
    )
    .unwrap();
    let heals = old["effects"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|e| e["kind"] == "heals")
        .unwrap();
    assert_eq!(
        heals
            .as_object_mut()
            .unwrap()
            .remove("insight_on_application"),
        Some(json!(true))
    );
    // The original talent order of the reference fixture.
    request["raid"]["parties"][0]["players"][0]["talentsString"] =
        json!("05002001--5050035153113051");
    let reference = prepare_json_with(
        &serde_json::to_vec(&request).unwrap(),
        "rust",
        Rules::GoReference,
    )
    .unwrap();
    assert!(reference["effects"]
        .as_array()
        .unwrap()
        .iter()
        .all(|e| e.get("insight_on_application").is_none()));
    for input in [old, reference] {
        let prepared = serde_json::from_value(input).unwrap();
        let result = simulate_prepared(&prepared).unwrap().result;
        assert_eq!(action_total(&result, 9841, "casts"), 300.0);
        assert_eq!(insight(&result), (0.0, 0.0));
    }
}
