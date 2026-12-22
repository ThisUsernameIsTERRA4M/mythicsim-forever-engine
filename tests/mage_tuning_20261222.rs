//! Mage tuning of 22 December 2026 (Kaivax, "Mage Tuning Incoming", 21 December): the base damage
//! of Pyroblast's and Fireball's impact, Fire Blast, Scorch, Arcane Missiles, Arcane Blast and
//! Arcane Wrath rises under Forever's rules. The Go reference keeps the client rows, and so do
//! the periodic damage, the spell power coefficients and every other Mage spell.

use forever_engine::{prepare_json_with, Rules};
use serde_json::Value;
use std::{collections::HashMap, fs, path::Path};

const PYROBLAST: &[i64] = &[11366, 12505, 12522, 12523, 12524, 12525, 12526, 18809];
const FIRE_BLAST: &[i64] = &[2136, 2137, 2138, 8412, 8413, 10197, 10199];
const FIREBALL: &[i64] = &[
    133, 143, 145, 3140, 8400, 8401, 8402, 10148, 10149, 10150, 10151, 25306,
];
const SCORCH: &[i64] = &[2948, 8444, 8445, 8446, 10205, 10206, 10207];
const ARCANE_MISSILES: &[i64] = &[7268, 7269, 7270, 8419, 8418, 10273, 10274, 25346];
const ARCANE_BLAST: &[i64] = &[400574, 1239696, 1239697, 1239699, 1239700];
const ARCANE_WRATH: &[i64] = &[1326079, 1326080, 1326081, 1326082];
const FROSTBOLT: i64 = 25304;

/// The Fire reference's talents in the current Forever tree (Pyroblast taken).
const FIRE_TALENTS: &str = "0502052001001-55500001230133031-003";

fn multiplier(spell_id: i64) -> f64 {
    for (ids, multiplier) in [
        (PYROBLAST, 1.11),
        (FIRE_BLAST, 1.09),
        (FIREBALL, 1.13),
        (SCORCH, 1.12),
        (ARCANE_MISSILES, 1.13),
        (ARCANE_BLAST, 1.14),
        (ARCANE_WRATH, 1.19),
    ] {
        if ids.contains(&spell_id) {
            return multiplier;
        }
    }
    1.0
}

/// The fixture's Mage with these talents. The fixtures carry talent strings of earlier trees,
/// which Forever's rules refuse, so each side prepares the string its own tree reads; a spell's
/// damage row does not depend on talents.
fn prepared(fixture: &str, talents: Option<&str>, rules: Rules) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/mage/prepared-v2")
        .join(fixture);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    if let Some(talents) = talents {
        request["raid"]["parties"][0]["players"][0]["talentsString"] = Value::from(talents);
    }
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{fixture}: {err:?}"))
}

/// `spell id -> (average, variance, spell power coefficient)` of every spell with a damage row.
fn rows(prepared: &Value) -> HashMap<i64, (f64, f64, f64)> {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|spell| spell["action_id"]["tag"].as_i64().unwrap_or(0) == 0)
        .filter_map(|spell| {
            let effect = &spell["damage_effect"];
            Some((
                spell["action_id"]["spell_id"].as_i64()?,
                (
                    effect["average"].as_f64()?,
                    effect["variance"].as_f64()?,
                    spell["bonus_coefficient"].as_f64().unwrap_or(0.0),
                ),
            ))
        })
        .collect()
}

#[test]
fn the_seven_spells_roll_the_announced_base_damage_and_nothing_else_moves() {
    let mut seen = Vec::new();
    for (fixture, talents, reference_fixture) in [
        (
            "fire-reference.request.json",
            Some(FIRE_TALENTS),
            "fire-reference.request.json",
        ),
        (
            "board-arcane-mage-20261119.request.json",
            None,
            "arcane-reference.request.json",
        ),
    ] {
        let forever = rows(&prepared(fixture, talents, Rules::Forever));
        let reference = rows(&prepared(reference_fixture, None, Rules::GoReference));
        for (id, (average, variance, coefficient)) in &forever {
            let Some((before, before_variance, before_coefficient)) = reference.get(id) else {
                continue;
            };
            let expected = before * multiplier(*id);
            assert!(
                (average - expected).abs() < 1e-9,
                "{fixture} spell {id}: {average} is not {expected}"
            );
            assert_eq!(variance, before_variance, "{fixture} spell {id} variance");
            assert_eq!(
                coefficient, before_coefficient,
                "{fixture} spell {id} coefficient"
            );
            seen.push(*id);
        }
    }
    for id in [18809, 10199, 25306, 10207, 25346, 1239700, FROSTBOLT] {
        assert!(seen.contains(&id), "spell {id} was not prepared");
    }
}

#[test]
fn pyroblast_and_fireball_keep_their_periodic_damage() {
    let forever = prepared(
        "fire-reference.request.json",
        Some(FIRE_TALENTS),
        Rules::Forever,
    );
    let reference = prepared("fire-reference.request.json", None, Rules::GoReference);
    let ticks = |prepared: &Value, kind: &str| -> Value {
        prepared["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|effect| effect["kind"] == kind)
            .unwrap_or_else(|| panic!("no {kind} effect"))
            .clone()
    };
    assert_eq!(ticks(&forever, "pyroblast"), ticks(&reference, "pyroblast"));
    assert_eq!(ticks(&forever, "fireball"), ticks(&reference, "fireball"));
}

/// The highest ranks at level 60: the client row's average base damage times the announced
/// percent. Arcane Wrath is only in the current Forever tree, so it has no reference side above.
#[test]
fn the_highest_ranks_roll_the_client_base_times_the_announced_percent() {
    let fire = rows(&prepared(
        "fire-reference.request.json",
        Some(FIRE_TALENTS),
        Rules::Forever,
    ));
    let arcane = rows(&prepared(
        "board-arcane-mage-20261119.request.json",
        None,
        Rules::Forever,
    ));
    for (rows, id, base, percent) in [
        (&fire, 18809, 583.0, 1.11),
        (&fire, 10199, 453.0, 1.09),
        (&fire, 25306, 483.0, 1.13),
        (&fire, 10207, 181.0, 1.12),
        (&arcane, 25346, 209.0, 1.13),
        (&arcane, 1239700, 236.0, 1.14),
        (&arcane, 1326082, 451.0, 1.19),
        (&arcane, FROSTBOLT, 0.0, 1.0),
    ] {
        let (average, _, _) = rows[&id];
        if id == FROSTBOLT {
            let reference = self::rows(&prepared(
                "arcane-reference.request.json",
                None,
                Rules::GoReference,
            ));
            assert_eq!(average, reference[&id].0, "Frostbolt keeps its row");
            continue;
        }
        assert!(
            (average - base * percent).abs() < 1e-9,
            "spell {id}: {average} is not {base} x {percent}"
        );
    }
}
