//! A Mage's staff imbue scrolls, from the client 1.60.1.71309 rows (wago.tools product wowf):
//! Scroll of Imbue Accuracy (277494, enchantment 8711: 5 hit rating, "increasing your chance to hit
//! with spells by 0.5%") and Scroll of Imbue Precision (277502, enchantment 8718: 14 crit rating,
//! "increasing your chance to critically hit by 1.0%"). The use spells' effect (type 360) is the
//! class imbue slot, so a scroll sits beside the permanent enchant and a stone or oil. Requests
//! name the scroll with the Rust-only `MageOptions.staff_imbue_id`.

use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

/// The Arcane board's request of 26 November 2026: Ironbark Staff with Revelation, Brilliant
/// Wizard Oil (`mhImbueId` 20749).
const ARCANE: &str =
    "fixtures/mage/prepared-v2/board-arcane-mage-aoe-revelation-20261126.request.json";

/// Ironbark Staff, the request's main hand.
const IRONBARK_STAFF: i64 = 20069;

fn request(scroll: Option<i32>) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(ARCANE);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(10);
    if let Some(id) = scroll {
        request["raid"]["parties"][0]["players"][0]["mage"]["options"]["classOptions"]
            ["staffImbueId"] = json!(id);
    }
    request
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

const STATS: [&str; 5] = [
    "SpellHitRating",
    "MeleeHitRating",
    "SpellCritRating",
    "MeleeCritRating",
    "SpellDamage",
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
        gains(&request(Some(277494)), &request(None), &STATS),
        [5.0, 5.0, 0.0, 0.0, 0.0]
    );
}

#[test]
fn precision_gives_14_crit_rating_beside_the_oil_and_revelation() {
    assert_eq!(
        gains(&request(Some(277502)), &request(None), &STATS),
        [0.0, 0.0, 14.0, 14.0, 0.0]
    );
}

/// The oil keeps its spell damage with a scroll on the staff: two slots, not one.
#[test]
fn the_scroll_stacks_with_the_oil() {
    let mut without_oil = request(Some(277494));
    without_oil["raid"]["parties"][0]["players"][0]["consumables"]["mhImbueId"] = json!(0);
    let oil = gains(&request(Some(277494)), &without_oil, &["SpellDamage"]);
    assert_eq!(oil, [36.0]);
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
    assert_eq!(
        gains(&dagger(Some(277502)), &dagger(None), &STATS),
        [0.0; 5]
    );
}

#[test]
fn another_item_is_refused() {
    let err = prepare(&request(Some(25121))).unwrap_err();
    assert!(err.contains("staff imbue 25121"), "{err}");
}
