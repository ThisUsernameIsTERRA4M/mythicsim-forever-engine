use forever_engine::{prepare_json_with, Rules};
use serde_json::Value;

fn coefficient(prepared: &Value, id: i32, periodic: bool) -> f64 {
    let spell = prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["action_id"]["spell_id"] == id)
        .unwrap();
    let source = if periodic { &spell["dot"] } else { spell };
    source["bonus_coefficient"].as_f64().unwrap()
}

#[test]
fn priest_healing_power_by_learned_rank() {
    let request = super::forever_request("holy-priest");
    let current = prepare_json_with(&request, "rust", Rules::Forever).unwrap();
    let reference = prepare_json_with(&request, "rust", Rules::GoReference).unwrap();
    // At 60 the first two ranks below reach the floor. Heal 4 is learned at
    // 34, Greater Heal 1 at 40. Flash Heal 5 and Renew 7 are learned at 44.
    for (id, periodic, full, share) in [
        (2050, false, 0.429, 0.10),
        (2053, false, 0.714, 0.10),
        (6064, false, 0.857, 0.55),
        (2060, false, 0.857, 0.85),
        (10963, false, 0.857, 1.0),
        (2061, false, 0.429, 0.10),
        (9473, false, 0.429, 0.45),
        (9474, false, 0.429, 0.75),
        (10915, false, 0.429, 1.0),
        (139, true, 0.2, 0.10),
        (6076, true, 0.2, 0.15),
        (6078, true, 0.2, 0.75),
        (10927, true, 0.2, 1.0),
        // Separate mechanics for shields, Prayer of Healing and Prayer of Mending.
        (17, false, 0.1, 1.0),
        (596, false, 0.286, 1.0),
        (401859, false, 0.429, 1.0),
    ] {
        let actual = coefficient(&current, id, periodic);
        assert!(
            (actual - full * share).abs() < 1e-7,
            "spell {id} got {actual}"
        );
        assert!((coefficient(&reference, id, periodic) - full).abs() < 1e-7);
    }
    let heals = current["effects"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|effect| effect["heals"].as_array())
        .flatten()
        .collect::<Vec<_>>();
    let rank = |id: i32| *heals.iter().find(|row| row["spell_id"] == id).unwrap();
    assert_eq!(rank(2050)["direct"]["average"], 51.0);
    assert_eq!(rank(6064)["direct"]["average"], 673.0);
    assert_eq!(rank(139)["tick"], 9.0);
}

#[test]
fn priest_uses_the_casters_level_for_lower_ranks() {
    let request = include_bytes!("../../../../fixtures/levels/holy-priest-L30.request.json");
    let prepared = prepare_json_with(request, "rust", Rules::Forever).unwrap();
    // The same Lesser Heal 1 and Renew 1 are only 29 and 22 levels old.
    assert!((coefficient(&prepared, 2050, false) - 0.429 * 0.40).abs() < 1e-7);
    assert!((coefficient(&prepared, 139, true) - 0.2 * 0.75).abs() < 1e-7);
    assert!((coefficient(&prepared, 2061, false) - 0.429).abs() < 1e-7);
}
