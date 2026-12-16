//! Shadowburn's lower ranks under Forever's rules: a rotation may cast any rank, and the ranks
//! share one cooldown. A custom rotation naming rank 5 never cast it, because only the highest
//! rank was registered.

use forever_engine::{prepare_json_with, simulate_prepared, Rules};
use serde_json::{json, Value};

/// Ranks 1 to 6.
const RANKS: [i64; 6] = [17877, 18867, 18868, 18869, 18870, 18871];
const COOLDOWN: f64 = 15.0;

fn request(ranks: &[i64]) -> Value {
    let mut request: Value = serde_json::from_str(include_str!(
        "../../../fixtures/warlock-shadowburn-ranks/destruction-rank-5.request.json"
    ))
    .unwrap();
    let casts: Vec<Value> = ranks
        .iter()
        .map(|id| json!({"action": {"castSpell": {"spellId": {"spellId": id}}}}))
        .collect();
    request["raid"]["parties"][0]["players"][0]["rotation"] =
        json!({"type": "TypeAPL", "priorityList": casts});
    request
}

/// Casts and damage a fight of each Shadowburn rank, in rank order.
fn casts(ranks: &[i64]) -> Vec<(f64, f64)> {
    let prepared = prepare_json_with(
        request(ranks).to_string().as_bytes(),
        "rust",
        Rules::Forever,
    )
    .unwrap();
    let result = simulate_prepared(&serde_json::from_value(prepared).unwrap())
        .unwrap()
        .result;
    let actions = result["raidMetrics"]["parties"][0]["players"][0]["actions"]
        .as_array()
        .unwrap()
        .clone();
    RANKS
        .iter()
        .map(|id| {
            let sum = |metric: &str| -> f64 {
                actions
                    .iter()
                    .filter(|action| action["id"]["spellId"] == *id)
                    .flat_map(|action| action["targets"].as_array().unwrap())
                    .map(|target| target[metric].as_f64().unwrap_or(0.0))
                    .sum()
            };
            (sum("casts") / 20.0, sum("damage") / 20.0)
        })
        .collect()
}

#[test]
fn every_rank_casts_when_the_rotation_names_it() {
    let mut last = 0.0;
    for (index, id) in RANKS.iter().enumerate() {
        let ranks = casts(&[*id]);
        for (other, (count, _)) in ranks.iter().enumerate() {
            assert_eq!(*count > 0.0, other == index, "rank {} of {id}", other + 1);
        }
        let (count, damage) = ranks[index];
        let per_cast = damage / count;
        assert!(
            per_cast > last,
            "rank {}: {per_cast} after {last}",
            index + 1
        );
        last = per_cast;
    }
}

#[test]
fn the_ranks_share_one_cooldown() {
    let ranks = casts(&[18870, 18871]);
    let total: f64 = ranks.iter().map(|(count, _)| count).sum();
    let alone = casts(&[18871])[5].0;
    assert!(total <= 135.0 / COOLDOWN + 1.0, "{total} casts");
    assert!(
        (total - alone).abs() < 0.5,
        "{total} with both, {alone} alone"
    );
}

#[test]
fn the_reference_rules_keep_the_highest_rank_alone() {
    let prepared = prepare_json_with(
        request(&[18871]).to_string().as_bytes(),
        "rust",
        Rules::GoReference,
    );
    let Ok(prepared) = prepared else { return };
    let spells = prepared["player"]["spells"].to_string();
    assert!(!spells.contains("18870"));
}
