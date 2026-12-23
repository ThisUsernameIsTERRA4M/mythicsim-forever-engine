//! Alcor's Sunrazor (14555) rolls spell 18833 on landed hits of the hand holding it.
//! The measured Forever rate is 1.95 procs per minute of the dagger's 1.3 second speed.

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};

#[test]
fn sunrazor_rolls_at_the_rate_of_the_rules_for_either_hand() {
    let fixture = include_str!("../fixtures/mage/prepared-v2/warrior-alcors-sunrazor.request.json");
    for (rules, ppm) in [(Rules::GoReference, 1.0), (Rules::Forever, 1.95)] {
        for offhand in [false, true] {
            let mut request: Value = serde_json::from_str(fixture).unwrap();
            let player = &mut request["raid"]["parties"][0]["players"][0];
            if rules == Rules::Forever {
                player["talentsString"] = json!("30303213102-050530035120100231-2");
            }
            let items = player["equipment"]["items"].as_array_mut().unwrap();
            assert_eq!(items[12]["id"], 14555);
            if offhand {
                items.swap(12, 13);
            }
            let prepared =
                prepare_json_with(request.to_string().as_bytes(), "rust", rules).unwrap();
            let effect = prepared["effects"]
                .as_array()
                .unwrap()
                .iter()
                .find(|e| e["trigger_aura"] == "Alcor's Sunrazor Proc")
                .unwrap();
            assert_eq!(effect["landed_only"], true);
            let rolls = effect["chances"].as_array().unwrap();
            assert!(!rolls.is_empty());
            for roll in rolls {
                let chance = roll["chance"].as_f64().unwrap();
                assert!(
                    (chance - ppm * 1.3 / 60.0).abs() < 1e-9,
                    "offhand {offhand}, chance {chance}"
                );
            }
        }
    }
}
