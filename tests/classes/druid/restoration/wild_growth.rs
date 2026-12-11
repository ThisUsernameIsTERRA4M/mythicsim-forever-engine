use serde_json::Value;

/// Two casts from the Restoration fixture. Every second has five independent crit rolls.
pub(super) fn check_first_two_casts(result: &Value) {
    let mut ticks = result["logs"].as_str().unwrap().lines().filter_map(|line| {
        line.split_once("{SpellID: 1238215} tick ")
            .map(|(_, hit)| hit)
    });
    for _ in 0..2 {
        for position in 0..7 {
            let tick = (97.0 + f64::from(3 - position) * 97.0 / 7.0 + 0.066 * 335.0) * 1.21;
            for _ in 0..5 {
                let hit = ticks.next().expect("seven Wild Growth ticks per player");
                let (outcome, amounts) = hit.split_once(" for ").unwrap();
                let (landed, amounts) = amounts.split_once(" healing, ").unwrap();
                let (overheal, _) = amounts.split_once(" overhealing.").unwrap();
                let raw = landed.parse::<f64>().unwrap() + overheal.parse::<f64>().unwrap();
                let multiplier = match outcome {
                    "Hit" => 1.0,
                    "Crit" => 1.5,
                    other => panic!("unexpected Wild Growth result {other}"),
                };
                assert!(
                    (raw - tick * multiplier).abs() < 0.0011,
                    "tick {position}: {hit}"
                );
            }
        }
    }
}

#[test]
fn prepared_wild_growth_accepts_flat_ticks_and_rejects_an_invalid_drop() {
    use forever_engine::{prepare_json, simulate_prepared};
    let mut input = prepare_json(&super::forever_request("restoration-druid"), "rust").unwrap();
    input["sim"]["iterations"] = 1.into();
    let rank = wild_growth_rank(&mut input);
    assert_eq!(
        rank.as_object_mut()
            .unwrap()
            .remove("tick_base_drop")
            .unwrap()
            .as_f64(),
        Some(97.0 / 7.0)
    );
    let legacy = serde_json::from_value(input.clone()).unwrap();
    let result = simulate_prepared(&legacy).unwrap().result;
    let first = result["logs"]
        .as_str()
        .unwrap()
        .lines()
        .find(|line| line.contains("{SpellID: 1238215} tick Hit"))
        .unwrap();
    assert!(
        first.contains("108.698 healing, 35.425 overhealing"),
        "{first}"
    );

    wild_growth_rank(&mut input)["tick_base_drop"] = 100.into();
    let invalid = serde_json::from_value(input).unwrap();
    assert!(simulate_prepared(&invalid).is_err());
}

fn wild_growth_rank(input: &mut Value) -> &mut Value {
    let heals = input["effects"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|effect| effect["kind"] == "heals")
        .unwrap()["heals"]
        .as_array_mut()
        .unwrap();
    heals
        .iter_mut()
        .find(|heal| heal["spell_id"] == 1238215)
        .unwrap()
}
