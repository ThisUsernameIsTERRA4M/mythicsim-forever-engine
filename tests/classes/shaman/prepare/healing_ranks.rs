use forever_engine::{prepare_json_with, Rules};
use serde_json::Value;

fn coefficient(prepared: &Value, id: i32) -> f64 {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|spell| spell["action_id"]["spell_id"] == id)
        .unwrap()["bonus_coefficient"]
        .as_f64()
        .unwrap()
}

#[test]
fn shaman_wave_and_chain_heal_ranks_keep_the_base_roll() {
    let request = super::forever_request("restoration-shaman");
    let current = prepare_json_with(&request, "rust", Rules::Forever).unwrap();
    let reference = prepare_json_with(&request, "rust", Rules::GoReference).unwrap();
    // At 60 a rank learned at 24 is at the floor, one learned at 32
    // keeps 45%, and a rank learned at 44 keeps its full coefficient.
    for (id, full, share) in [
        (331, 0.429, 0.10),
        (939, 0.857, 0.10),
        (959, 0.857, 0.45),
        (8005, 0.857, 0.85),
        (10396, 0.857, 1.0),
        (8004, 0.429, 0.10),
        (8008, 0.429, 0.25),
        (8010, 0.429, 0.65),
        (10466, 0.429, 1.0),
        (1064, 0.714, 0.85),
        (10622, 0.714, 1.0),
        (10623, 0.714, 1.0),
    ] {
        let actual = coefficient(&current, id);
        assert!(
            (actual - full * share).abs() < 1e-7,
            "spell {id} got {actual}"
        );
        assert!((coefficient(&reference, id) - full).abs() < 1e-7);
    }
    let heals = current["effects"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|effect| effect["heals"].as_array())
        .flatten()
        .collect::<Vec<_>>();
    let rank = |id: i32| *heals.iter().find(|row| row["spell_id"] == id).unwrap();
    assert_eq!(rank(959)["direct"]["average"], 500.0);
    assert_eq!(rank(8010)["direct"]["average"], 316.0);
    assert_eq!(rank(1064)["direct"]["average"], 263.0);
    assert_eq!(rank(1064)["jump_multiplier"], 0.5);
    assert_eq!(rank(1064)["hot_bonus"]["multiplier"], 1.25);
}

#[test]
fn shaman_uses_the_casters_level_for_lower_ranks() {
    let request = include_bytes!("../../../../fixtures/levels/restoration-shaman-L42.request.json");
    let prepared = prepare_json_with(request, "rust", Rules::Forever).unwrap();
    // The rank learned at 24 is now just 18 levels old. Chain Heal 1 is new.
    assert!((coefficient(&prepared, 939) - 0.857 * 0.95).abs() < 1e-7);
    assert!((coefficient(&prepared, 1064) - 0.714).abs() < 1e-7);
}
