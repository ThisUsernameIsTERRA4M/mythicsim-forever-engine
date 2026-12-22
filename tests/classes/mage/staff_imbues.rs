//! A Mage's staff imbue scrolls, from the client 1.60.1.71542 rows (wago.tools product wowf):
//! Scroll of Imbue Accuracy (277494, enchantment 8711: 5 hit rating, "increasing your chance to hit
//! with spells by 0.5%"), Scroll of Imbue Precision (277502, enchantment 8718: 14 crit rating,
//! "increasing your chance to critically hit by 1.0%"), and the school scrolls, whose enchantments
//! raise one school's spell damage: Greater Flame (277500, enchantment 8716, 20 Fire: "increasing
//! damage done with Fire spells and effects by up to 20"), Greater Frost (277501, enchantment 8717,
//! 20 Frost), Flame (277497, enchantment 8713, 12 Fire), Frost (277485, enchantment 8709, 8 Frost)
//! and Lesser Flame (274947, enchantment 8700, 4 Fire). The use spells' effect (type 360) is the
//! class imbue slot, so a scroll sits beside the permanent enchant and a stone or oil, and a Mage
//! has one scroll. Requests name the scroll with the Rust-only `MageOptions.staff_imbue_id`.

use forever_engine::contracts::prepared_v2::PreparedV2;
use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};

/// The Arcane board's request of 26 November 2026: Ironbark Staff with Revelation, Brilliant
/// Wizard Oil (`mhImbueId` 20749).
const ARCANE: &str =
    "fixtures/mage/prepared-v2/board-arcane-mage-aoe-revelation-20261126.request.json";

/// Ironbark Staff, the request's main hand.
const IRONBARK_STAFF: i64 = 20069;

/// The Fire and Frost boards' requests of 21 December 2026 (240 seconds, one target): both wear
/// the Elemental Mage Staff with Revelation and Wizard Oil, and neither names a scroll.
const FIRE: &str = "fixtures/mage/prepared-v2/board-fire-mage-20261221.request.json";
const FROST: &str = "fixtures/mage/prepared-v2/board-frost-mage-20261221.request.json";

/// Elemental Mage Staff, the Fire and Frost requests' main hand.
const ELEMENTAL_MAGE_STAFF: i64 = 944;

const ACCURACY: i32 = 277494;
const PRECISION: i32 = 277502;
const GREATER_FLAME: i32 = 277500;
const GREATER_FROST: i32 = 277501;
const FLAME: i32 = 277497;
const FROST_SCROLL: i32 = 277485;
const LESSER_FLAME: i32 = 274947;

fn request_of(fixture: &str, scroll: Option<i32>, iterations: u32) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(iterations);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    if let Some(id) = scroll {
        request["raid"]["parties"][0]["players"][0]["mage"]["options"]["classOptions"]
            ["staffImbueId"] = json!(id);
    }
    request
}

fn request(scroll: Option<i32>) -> Value {
    request_of(ARCANE, scroll, 10)
}

/// The fixture's result over 200 fights of its own seed, with `scroll` on the staff.
fn result(fixture: &str, scroll: Option<i32>) -> Value {
    let prepared = prepare(&request_of(fixture, scroll, 200)).unwrap();
    let prepared: PreparedV2 = serde_json::from_value(prepared).unwrap();
    forever_engine::simulate_prepared(&prepared).unwrap().result
}

/// The fixture's damage a second (`result`).
fn dps(fixture: &str, scroll: Option<i32>) -> f64 {
    result(fixture, scroll)["raidMetrics"]["dps"]["avg"]
        .as_f64()
        .unwrap()
}

/// The damage of each of the player's actions, by its id.
fn damage_by_action(result: &Value) -> BTreeMap<String, f64> {
    result["raidMetrics"]["parties"][0]["players"][0]["actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|action| {
            let damage = action["targets"]
                .as_array()
                .unwrap()
                .iter()
                .map(|target| target["damage"].as_f64().unwrap_or(0.0))
                .sum();
            (action["id"].to_string(), damage)
        })
        .collect()
}

fn prepare(request: &Value) -> Result<Value, String> {
    prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .map_err(|err| format!("{err:?}"))
}

fn stat(prepared: &Value, name: &str) -> f64 {
    prepared["player"]["stats"][name].as_f64().unwrap_or(0.0)
}

/// What the scroll adds to each stat of `names`.
fn gains(request_with: &Value, request_without: &Value, names: &[&str]) -> Vec<f64> {
    let with = prepare(request_with).unwrap();
    let without = prepare(request_without).unwrap();
    names
        .iter()
        .map(|name| stat(&with, name) - stat(&without, name))
        .collect()
}

const STATS: [&str; 7] = [
    "SpellHitRating",
    "MeleeHitRating",
    "SpellCritRating",
    "MeleeCritRating",
    "SpellDamage",
    "FireDamage",
    "FrostDamage",
];

#[test]
fn the_request_wears_a_staff() {
    let request = request(None);
    let items = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array()
        .unwrap();
    assert!(items.iter().any(|item| item["id"] == IRONBARK_STAFF));
}

#[test]
fn accuracy_gives_5_hit_rating_beside_the_oil_and_revelation() {
    assert_eq!(
        gains(&request(Some(ACCURACY)), &request(None), &STATS),
        [5.0, 5.0, 0.0, 0.0, 0.0, 0.0, 0.0]
    );
}

#[test]
fn precision_gives_14_crit_rating_beside_the_oil_and_revelation() {
    assert_eq!(
        gains(&request(Some(PRECISION)), &request(None), &STATS),
        [0.0, 0.0, 14.0, 14.0, 0.0, 0.0, 0.0]
    );
}

/// Each school scroll gives its enchantment's amount to its own school and nothing else.
#[test]
fn a_school_scroll_gives_its_schools_spell_damage() {
    for (scroll, fire, frost) in [
        (GREATER_FLAME, 20.0, 0.0),
        (GREATER_FROST, 0.0, 20.0),
        (FLAME, 12.0, 0.0),
        (FROST_SCROLL, 0.0, 8.0),
        (LESSER_FLAME, 4.0, 0.0),
    ] {
        assert_eq!(
            gains(&request(Some(scroll)), &request(None), &STATS),
            [0.0, 0.0, 0.0, 0.0, 0.0, fire, frost],
            "scroll {scroll}"
        );
    }
}

/// The oil keeps its spell damage with a scroll on the staff: two slots, not one.
#[test]
fn the_scroll_stacks_with_the_oil() {
    for scroll in [ACCURACY, GREATER_FLAME, GREATER_FROST] {
        let mut without_oil = request(Some(scroll));
        without_oil["raid"]["parties"][0]["players"][0]["consumables"]["mhImbueId"] = json!(0);
        let oil = gains(&request(Some(scroll)), &without_oil, &["SpellDamage"]);
        assert_eq!(oil, [36.0], "scroll {scroll}");
    }
}

/// Only a staff takes the imbue: on a dagger it adds nothing.
#[test]
fn a_main_hand_that_is_not_a_staff_takes_nothing() {
    let dagger = |scroll| {
        let mut request = request(scroll);
        for item in request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
            .as_array_mut()
            .unwrap()
        {
            if item["id"] == IRONBARK_STAFF {
                *item = json!({ "id": 776 });
            }
        }
        request
    };
    for scroll in [PRECISION, GREATER_FLAME, GREATER_FROST] {
        assert_eq!(
            gains(&dagger(Some(scroll)), &dagger(None), &STATS),
            [0.0; 7],
            "scroll {scroll}"
        );
    }
}

/// Wizard Oil's spell (25121), a Mage scroll that is not modelled (Quickening, 277495) and the
/// Spellbreak scroll (277503) are no staff imbue. The refusal lists the scrolls that are.
#[test]
fn another_item_is_refused() {
    for id in [25121, 277495, 277503] {
        let err = prepare(&request(Some(id))).unwrap_err();
        assert!(err.contains(&format!("staff imbue {id}")), "{err}");
        for scroll in [
            "Imbue Accuracy (277494)",
            "Imbue Precision (277502)",
            "Imbue Greater Flame (277500)",
            "Imbue Greater Frost (277501)",
            "Imbue Flame (277497)",
            "Imbue Frost (277485)",
            "Imbue Lesser Flame (274947)",
        ] {
            assert!(err.contains(scroll), "{err}");
        }
    }
}

/// The field is a Mage's alone: another class's options have no such field, so a Shadow Priest
/// (the board request of 19 November 2026) naming a scroll is refused, as before.
#[test]
fn another_class_has_no_staff_imbue() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/mage/prepared-v2/board-shadow-priest-20261119.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(1);
    assert!(prepare(&request).is_ok());
    request["raid"]["parties"][0]["players"][0]["dpsPriest"]["options"]["classOptions"]
        ["staffImbueId"] = json!(GREATER_FLAME);
    let err = prepare(&request).unwrap_err();
    assert!(err.contains("unknown field"), "{err}");
    assert!(err.contains("staffImbueId"), "{err}");
}

#[test]
fn the_fire_and_frost_requests_wear_a_staff_and_no_scroll() {
    for fixture in [FIRE, FROST] {
        let request = request_of(fixture, None, 1);
        let player = &request["raid"]["parties"][0]["players"][0];
        let items = player["equipment"]["items"].as_array().unwrap();
        assert!(items.iter().any(|item| item["id"] == ELEMENTAL_MAGE_STAFF));
        assert!(player["mage"]["options"]["classOptions"]["staffImbueId"].is_null());
    }
}

/// A Fire Mage's fight gains from Greater Flame and takes nothing from Greater Frost.
#[test]
fn greater_flame_raises_a_fire_mages_damage() {
    let without = dps(FIRE, None);
    let flame = dps(FIRE, Some(GREATER_FLAME));
    assert!(flame > without * 1.005, "{flame} against {without}");
    // The lower ranks give less.
    let rank_two = dps(FIRE, Some(FLAME));
    let rank_one = dps(FIRE, Some(LESSER_FLAME));
    assert!(without < rank_one && rank_one < rank_two && rank_two < flame);
    assert_eq!(dps(FIRE, Some(GREATER_FROST)), without);
}

/// A Frost Mage's fight gains from Greater Frost. Greater Flame reaches its one Fire spell alone,
/// the Fire Blast (10199) its rotation casts now and then: every Frost spell deals what it dealt.
#[test]
fn greater_frost_raises_a_frost_mages_damage_and_greater_flame_only_its_fire_blast() {
    let without = dps(FROST, None);
    let frost = dps(FROST, Some(GREATER_FROST));
    assert!(frost > without * 1.005, "{frost} against {without}");
    assert!(without < dps(FROST, Some(FROST_SCROLL)));

    let bare = damage_by_action(&result(FROST, None));
    let flame = damage_by_action(&result(FROST, Some(GREATER_FLAME)));
    let moved: Vec<&String> = bare
        .iter()
        .filter(|(id, damage)| flame[*id] != **damage)
        .map(|(id, _)| id)
        .collect();
    assert_eq!(moved.len(), 1, "{moved:?}");
    assert!(moved[0].contains("10199"), "{moved:?}");
    assert!(flame[moved[0]] > bare[moved[0]]);
    let with_flame = dps(FROST, Some(GREATER_FLAME));
    assert!(
        with_flame < without * 1.0002,
        "{with_flame} against {without}"
    );
}
