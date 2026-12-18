//! Rotation conditions and casts that name a unit: what the gate accepts and refuses when a
//! `castSpell` names a target, and what the units in dot and aura values mean. Their Go result
//! and first-fight log goldens are compared with every other supported case in
//! `mage/prepared_v2.rs`; the variants compared with the pinned Go engine are in
//! validation/2026-10-06-rotation-target-fields.

use super::refusal_codes;
use serde_json::{json, Value};
use std::{fs, path::Path};

fn fixture(case: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("fixtures/mage/prepared-v2/{case}.prepared.json"));
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

/// The case with these items first in its rotation, in a fight of `targets` targets.
fn with_items(case: &str, targets: u32, items: Vec<Value>) -> Value {
    let mut value = fixture(case);
    // The exporter writes the count only for a fight against several targets.
    if targets > 1 {
        value["encounter"]["target_count"] = json!(targets);
    }
    let list = value["player"]["rotation"]["priorityList"]
        .as_array_mut()
        .unwrap();
    list.splice(0..0, items);
    value
}

fn cast_at(spell: i32, target: Value) -> Value {
    json!({"action": {"castSpell": {"spellId": {"spellId": spell}, "target": target}}})
}

/// Why the gate refuses the input; empty when it supports it.
fn refused(value: Value) -> Vec<(&'static str, String)> {
    refusal_codes(value)
}

fn assert_supported(value: Value) {
    assert_eq!(refused(value), []);
}

const SECOND: fn() -> Value = || json!({"type": "Target", "index": 1});

/// Naming the caster changes which unit gets the cast in the action metrics. The aura and
/// its effect on the rest of the rotation must match a cast with the default target.
#[test]
fn class_buffs_cast_on_self_match_the_default_target() {
    use forever_engine::{prepare_json_with, simulate_prepared, Rules};

    let simulate = |request: &Value| {
        let prepared = prepare_json_with(
            &serde_json::to_vec(request).unwrap(),
            "rust",
            Rules::Forever,
        )
        .unwrap();
        simulate_prepared(&serde_json::from_value(prepared).unwrap())
            .unwrap()
            .result
    };
    for (case, spells) in [
        (
            "mage/prepared-v2/board-arcane-mage-20261119",
            &[12042, 12043][..],
        ),
        (
            "mage/prepared-v2/board-warrior-20261119",
            &[12328, 1719, 18499],
        ),
        (
            "mage/prepared-v2/board-protection-warrior-20261119",
            &[12975],
        ),
        ("class-tuning-20261204/elemental-shaman", &[16166]),
        ("class-tuning-20261204/shadow-priest", &[15473]),
        ("class-tuning-20261204/feral-bear-druid", &[5229]),
        (
            "forever-gaps/affliction-warlock-aoe-board-20261203",
            &[18288],
        ),
    ] {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("fixtures/{case}.request.json"));
        let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        request["encounter"]["duration"] = json!(30);
        request["encounter"]["durationVariation"] = json!(0);
        request["simOptions"] =
            json!({"iterations": 1, "randomSeed": "271828", "debugFirstIteration": true});
        for &spell in spells {
            let mut input = request.clone();
            let priority =
                &mut input["raid"]["parties"][0]["players"][0]["rotation"]["priorityList"];
            priority.as_array_mut().unwrap().insert(
                0,
                json!({
                    "action": {"castSpell": {"spellId": {"spellId": spell}}}
                }),
            );
            let baseline = simulate(&input);
            input["raid"]["parties"][0]["players"][0]["rotation"]["priorityList"][0]["action"]
                ["castSpell"]["target"] = json!({"type": "Self"});
            let result = simulate(&input);
            let player = &result["raidMetrics"]["parties"][0]["players"][0];
            let reference = &baseline["raidMetrics"]["parties"][0]["players"][0];
            let cast = player["actions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["id"]["spellId"] == spell)
                .unwrap();
            assert!(
                cast["targets"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|t| t["unitIndex"] == player["unitIndex"]
                        && t["casts"].as_u64().unwrap_or(0) > 0),
                "{case} {spell}"
            );
            assert_eq!(player["auras"], reference["auras"], "{case} {spell}");
            assert_eq!(player["dps"], reference["dps"], "{case} {spell}");
            assert_eq!(result["logs"], baseline["logs"], "{case} {spell}");
        }
    }
}

#[test]
fn a_warlock_casts_a_curse_and_a_dot_at_other_targets() {
    let items = vec![
        cast_at(1311680, SECOND()),
        cast_at(25311, json!({"type": "NextTarget"})),
        cast_at(11713, json!({"type": "PreviousTarget"})),
    ];
    assert_supported(with_items("production-affliction-warlock", 3, items));
}

/// A target past the fight's is no unit, so Go drops the action and nothing reaches it.
#[test]
fn a_cast_at_a_target_the_fight_lacks_is_dropped() {
    let items = vec![cast_at(25311, json!({"type": "Target", "index": 4}))];
    assert_supported(with_items(
        "production-affliction-warlock",
        3,
        items.clone(),
    ));
    assert_supported(with_items(
        "production-marksmanship-hunter",
        1,
        vec![cast_at(25295, SECOND())],
    ));
}

/// A Hunter's shots and Serpent Sting (25295) land on the target they are cast at, the sting
/// with a dot and an attack power snapshot of that target's own.
#[test]
fn a_hunter_casts_its_shots_and_serpent_sting_at_other_targets() {
    let items = vec![
        cast_at(25295, SECOND()),
        cast_at(20904, SECOND()),
        cast_at(2643, json!({"type": "Target", "index": 2})),
        cast_at(1310786, SECOND()),
    ];
    assert_supported(with_items("production-marksmanship-hunter", 3, items));
}

/// A spell its class has not checked at another target is refused there by name: Summon Hawk
/// (1293527) keeps its hawks on the first target.
#[test]
fn a_spell_not_checked_against_casts_at_other_targets_is_refused() {
    let refusals = refusal_codes(with_items(
        "production-marksmanship-hunter",
        3,
        vec![cast_at(1293527, SECOND())],
    ));
    assert!(
        refusals.contains(&(
            "several_targets_unsupported",
            "spell 1293527 at a target past the first is not supported for ClassHunter yet".into()
        )),
        "{refusals:?}"
    );
}

/// A Searing Pain (17923) at another target brands that target, whose own charges the demon's
/// hits on it spend, as Go's `DemonicBrandAuras` does.
#[test]
fn demonic_brand_lands_on_each_target() {
    assert_supported(with_items(
        "production-demonology-warlock",
        3,
        vec![cast_at(17923, SECOND())],
    ));
}

/// A change of target moves the current target: the casts after it land where it points.
#[test]
fn a_change_of_target_is_followed() {
    assert_supported(with_items(
        "production-demonology-warlock",
        3,
        vec![json!({"action": {"changeTarget": {"newTarget": {"type": "NextTarget"}}}})],
    ));
    // Before the pull the current target stays the first.
    let mut value = with_items("production-demonology-warlock", 3, vec![]);
    value["player"]["rotation"]["prepullActions"] = json!([{
        "action": {"changeTarget": {"newTarget": {"type": "NextTarget"}}},
        "doAtValue": {"const": {"val": "-1s"}},
    }]);
    assert!(refused(value)
        .iter()
        .any(|(code, reason)| *code == "several_targets_unsupported"
            && reason.contains("a change of target to a unit other than the first target")));
}

/// A channel with a dot on its target keeps the dot aura on the first target; Evocation's
/// dot is the mage's own.
#[test]
fn a_channel_with_a_target_dot_is_cast_at_the_first_target_only() {
    let refusals = refusal_codes(with_items(
        "production-fire",
        3,
        vec![cast_at(25345, SECOND())],
    ));
    assert!(
        refusals.iter().any(|(code, reason)| *code == "several_targets_unsupported"
            && reason.ends_with("castSpell of spell 25345 on target 2: a channel keeps its dot on the first target")),
        "{refusals:?}"
    );
    assert_supported(with_items(
        "production-fire",
        3,
        vec![cast_at(12051, SECOND()), cast_at(25306, SECOND())],
    ));
}

#[test]
fn a_cast_on_the_player_is_refused() {
    let refusals = refusal_codes(with_items(
        "production-affliction-warlock",
        1,
        vec![cast_at(11689, json!({"type": "Self"}))],
    ));
    assert!(
        refusals
            .iter()
            .any(|(code, reason)| *code == "several_targets_unsupported"
                && reason.ends_with("castSpell of spell 11689 on the player is unsupported")),
        "{refusals:?}"
    );
}

/// A harmful spell whose dot sits on its target never casts at the player, so a line aiming
/// Corruption at the warlock is supported; Life Tap at the player stays refused (above).
#[test]
fn a_harmful_dot_aimed_at_the_player_is_supported() {
    assert_supported(with_items(
        "production-affliction-warlock",
        1,
        vec![cast_at(25311, json!({"type": "Self"}))],
    ));
}

#[test]
fn units_outside_scope_are_refused_with_the_rotation_code() {
    let item = json!({"action": {"castSpell": {"spellId": {"spellId": 25307}},
        "condition": {"dotIsActive": {"spellId": {"spellId": 25311},
            "targetUnit": {"type": "Pet", "owner": {"type": "Self"}}}}}});
    let reason = r#"rotation item 1: dotIsActive targetUnit {"owner":{"type":"Self"},"type":"Pet"} is unsupported"#;
    let refusals = refusal_codes(with_items("production-affliction-warlock", 3, vec![item]));
    assert!(
        refusals.contains(&("rotation_unsupported", reason.into())),
        "{refusals:?}"
    );
}

/// Go builds no action for a cast whose target names no unit, and a read of an aura on such a
/// unit reads an aura nobody has: the sets of all targets and all players and a player past the
/// raid's one. Go reads no index or owner of a reference whose type has none.
#[test]
fn units_that_name_no_unit_are_supported() {
    for unit in [
        json!({"type": "AllTargets"}),
        json!({"type": "AllPlayers"}),
        json!({"type": "Player", "index": 3}),
        json!({"type": "AllTargets", "owner": {"type": "Self"}}),
    ] {
        for kind in ["castSpell", "castFriendlySpell"] {
            let mut item = cast_at(25311, unit.clone());
            let body = item["action"]["castSpell"].take();
            item["action"] = json!({ kind: body });
            assert_supported(with_items("production-affliction-warlock", 3, vec![item]));
        }
        let aura = json!({"action": {"castSpell": {"spellId": {"spellId": 25307}},
            "condition": {"auraIsActive": {"auraId": {"spellId": 1311680},
                "sourceUnit": unit.clone()}}}});
        assert_supported(with_items("production-affliction-warlock", 3, vec![aura]));
    }
    let item = cast_at(25311, json!({"type": "CurrentTarget", "index": 2}));
    assert_supported(with_items("production-affliction-warlock", 3, vec![item]));
}

/// The three forms the shadow sims refused with no target involved.
#[test]
fn a_dot_without_a_spell_an_ordered_boolean_and_an_inactive_aura_are_supported() {
    let conditions = [
        json!({"dotIsActive": {}}),
        json!({"cmp": {"op": "OpGt", "lhs": {"dotIsActive": {"spellId": {"spellId": 25311}}},
            "rhs": {"auraIsActive": {"auraId": {"spellId": 1311680}}}}}),
        json!({"auraIsInactive": {"auraId": {"spellId": 1311680},
            "sourceUnit": {"type": "CurrentTarget"}}}),
        json!({"auraIsInactive": {"auraId": {"spellId": 17941}}}),
    ];
    for condition in conditions {
        let item = json!({"action": {"castSpell": {"spellId": {"spellId": 25307}},
            "condition": condition}});
        assert_supported(with_items("production-affliction-warlock", 1, vec![item]));
    }
}
