use serde_json::{json, Value};

/// Each of seven ticks has five independent crit rolls. Gear and talents come from the fixture.
pub(super) fn check_casts(result: &Value, spell: i32, base: f64, casts: u32) {
    let marker = format!("{{SpellID: {spell}}} tick ");
    let mut ticks = result["logs"]
        .as_str()
        .unwrap()
        .lines()
        .filter_map(|line| line.split_once(marker.as_str()).map(|(_, hit)| hit));
    for _ in 0..casts {
        for position in 0..7 {
            let tick = (base + f64::from(3 - position) * base / 7.0 + 0.066 * 335.0) * 1.21;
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
fn lower_ranks_frontload_the_base_heal_across_seven_ticks() {
    for (spell, base) in [(408120, 48.0), (1238214, 70.0)] {
        let mut request = super::request_value("restoration-druid");
        request["encounter"]["duration"] = json!(11);
        request["encounter"]["durationVariation"] = json!(0);
        request["simOptions"]["iterations"] = json!(1);
        super::rotation_of(&mut request)["priorityList"] = json!([{"action": {"castSpell": {
            "spellId": {"spellId": spell}, "target": {"type": "Self"}
        }}}]);
        check_casts(&super::run_value(&request), spell, base, 1);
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
