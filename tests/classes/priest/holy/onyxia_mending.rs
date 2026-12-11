use forever_engine::{check_prepared, prepare_json_with, simulate_prepared, Rules};
use serde_json::{json, Value};

fn prepare(boss: i32, rank: i32, rules: Rules) -> Value {
    let mut request: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/healers/holy-priest.request.json"
    ))
    .unwrap();
    request["encounter"]["targets"][0]["id"] = json!(boss);
    request["encounter"]["duration"] = json!(600.0);
    request["simOptions"] = json!({"iterations": 100, "randomSeed": "409"});
    request["raid"]["parties"][0]["players"][0]["rotation"] = json!({
        "type": "TypeAPL",
        "priorityList": [
            {"action": {"castSpell": {"spellId": {"spellId": rank}, "target": {"type": "Self"}},
             "condition": {"cmp": {"lhs": {"spellCpm": {"spellId": {"spellId": rank}}},
             "op": "OpLt", "rhs": {"const": {"val": "2.75"}}}}}},
            {"action": {"wait": {"duration": {"const": {"val": "250ms"}}}}}
        ]
    });
    prepare_json_with(&serde_json::to_vec(&request).unwrap(), "rust", rules).unwrap()
}

fn charges(prepared: Value, rank: i64) -> f64 {
    let model = serde_json::from_value(prepared).unwrap();
    check_prepared(&model).unwrap();
    let result = simulate_prepared(&model).unwrap().result;
    super::players_a_cast(&result, rank)
}

#[test]
fn rank_three_mending_follows_onyxia_damage_and_direct_heals() {
    let rank = 1_240_827;
    let observed = charges(prepare(10184, rank, Rules::Forever), i64::from(rank));
    assert!(
        (2.0..2.4).contains(&observed),
        "{observed} triggers per cast"
    );
    let generic = charges(prepare(0, rank, Rules::Forever), i64::from(rank));
    assert!((4.1..4.6).contains(&generic), "{generic} triggers per cast");
    let lower = 401_859;
    let onyxia = prepare(10184, lower, Rules::Forever);
    assert_eq!(
        charges(onyxia, i64::from(lower)),
        charges(prepare(0, lower, Rules::Forever), i64::from(lower))
    );
    assert_eq!(
        charges(prepare(10184, rank, Rules::GoReference), i64::from(rank)),
        5.0
    );
}
