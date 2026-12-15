//! Forever changes of 13 December 2026:
//!
//! - Wyr'raendor, the Rotcleaver (278217) procs Rotcleaver (1306622), a Nature hit on the target and
//!   its nearest ally, at the rate public logs measured, 1.8 a minute
//!   (`shared_items::MEASURED_CHANCE_ON_HIT_PPM`). Before, the axe was worn without its proc.
//! - Blizzard's hotfixes of 11 December 2026 raise the lower ranks of Power Word: Shield and Drain
//!   Life (and of Ice Barrier, Mana Shield, Fire Ward and Frost Ward), "to improve leveling gameplay
//!   without increasing player power at level 60" (`hotfix_113554::LOWER_RANKS_114997`). A levelled
//!   priest's shield absorbs more; a level 60 character's top ranks are unchanged.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const SHAMAN: &str = "fixtures/forever-drift-20261213/enhancement-shaman-rotcleaver.request.json";
const PRIEST: &str = "fixtures/levels/healer-priest-L38-no-shadowfiend.request.json";
const WARLOCK: &str = "fixtures/levels/affliction-warlock-L30.request.json";

const ROTCLEAVER_AXE: i64 = 278217;
const ROTCLEAVER: i64 = 1306622;

fn request(fixture: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(20);
    request
}

fn prepared_with(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"))
}

fn prepared(request: &Value) -> Value {
    prepared_with(request, Rules::Forever)
}

fn simulate(value: &Value) -> Value {
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    result["raidMetrics"]["parties"][0]["players"][0].clone()
}

/// The axe swapped for the board's Manual Crowd Pummeler (9449).
fn with_pummeler() -> Value {
    let mut request = request(SHAMAN);
    let main_hand = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|item| item["id"] == ROTCLEAVER_AXE)
        .expect("the fixture wears the axe");
    main_hand["id"] = json!(9449);
    request
}

/// Rotcleaver's landed hits by target in a player's results.
fn rotcleaver_hits(player: &Value) -> Vec<f64> {
    player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"]["spellId"] == ROTCLEAVER)
        .flat_map(|action| action["targets"].as_array().unwrap().clone())
        .map(|target| {
            let count = |metric: &str| target[metric].as_f64().unwrap_or(0.0);
            count("hits") + count("crits")
        })
        .collect()
}

/// The axe's chance on hit is prepared and cast, and the board's own weapon casts nothing.
#[test]
fn the_rotcleaver_casts_its_proc() {
    let with = prepared(&request(SHAMAN));
    assert!(with.to_string().contains(&ROTCLEAVER.to_string()));
    let hits = rotcleaver_hits(&simulate(&with));
    assert!(hits.iter().sum::<f64>() > 0.0, "{hits:?}");

    let bare = prepared(&with_pummeler());
    assert!(!bare.to_string().contains(&ROTCLEAVER.to_string()));
    assert!(rotcleaver_hits(&simulate(&bare)).is_empty());
}

/// Rotcleaver rolls 1.8 procs a minute of the axe's own speed: 3.7 seconds since the item pass
/// of 14 December 2026 (3.4 when the rate was counted).
#[test]
fn the_rotcleaver_rolls_its_measured_rate() {
    let with = prepared(&request(SHAMAN));
    let proc = with["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| {
            effect["trigger_aura"]
                .as_str()
                .is_some_and(|aura| aura.contains("Rotcleaver"))
        })
        .expect("the axe's chance on hit");
    let chances = proc["chances"].as_array().unwrap();
    assert!(!chances.is_empty());
    for chance in chances {
        let chance = chance["chance"].as_f64().unwrap();
        assert!(
            (chance - 1.8 * 3.7 / 60.0).abs() < 1e-9,
            "{chance} is not 1.8 a minute of 3.7 s"
        );
    }
}

/// With a second target the proc also hits the target's nearest ally.
#[test]
fn the_rotcleaver_hits_a_second_target() {
    let mut request = request(SHAMAN);
    let target = request["encounter"]["targets"][0].clone();
    request["encounter"]["targets"] = json!([target.clone(), target]);
    let hits = rotcleaver_hits(&simulate(&prepared(&request)));
    // One entry per enemy, then the units the results list beside them.
    assert!(hits.len() >= 2, "{hits:?}");
    assert!(hits[0] > 0.0 && hits[1] > 0.0, "{hits:?}");
    assert!(hits[2..].iter().all(|hits| *hits == 0.0), "{hits:?}");
}

/// The shield absorb a prepared healer carries for a Power Word: Shield rank.
fn shield_absorb(prepared: &Value, spell: i64) -> f64 {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|effect| effect["heals"].as_array())
        .flatten()
        .find(|heal| heal["spell_id"] == spell)
        .and_then(|heal| heal["absorb"].as_f64())
        .unwrap_or_else(|| panic!("no Power Word: Shield {spell}"))
}

/// A level 38 priest's Power Word: Shield (rank 6, 6066) absorbs 478 + 2 x 3.4 under Forever's
/// rules, 368 + 2 x 2.6 under the Go reference's frozen rows.
#[test]
fn a_levelled_priests_shield_absorbs_more() {
    let request = request(PRIEST);
    assert_eq!(shield_absorb(&prepared(&request), 6066), 484.0);
    assert_eq!(
        shield_absorb(&prepared_with(&request, Rules::GoReference), 6066),
        373.0
    );
}

/// The tick a prepared warlock's Drain Life deals.
fn drain_life_tick(prepared: &Value) -> f64 {
    let effect = prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "drain_life")
        .expect("the warlock's Drain Life");
    effect["tick_base"]
        .as_f64()
        .unwrap_or_else(|| panic!("no tick in {effect}"))
}

/// A level 30 warlock's Drain Life (rank 3, 709) drains 26 a tick under Forever's rules, 22 under
/// the frozen rows.
#[test]
fn a_levelled_warlocks_drain_life_drains_more() {
    let request = request(WARLOCK);
    assert_eq!(drain_life_tick(&prepared(&request)), 26.0);
    assert_eq!(
        drain_life_tick(&prepared_with(&request, Rules::GoReference)),
        22.0
    );
}
