//! A multidot of a bane under Forever's rules (`multidot_keeps_other_bane`): it passes over a
//! target holding the Warlock's other bane, so Bane of Doom on the main target and a multidot of
//! Bane of Agony keep Doom there and put Agony on the rest. The reference's multidot reads only
//! its own dot and casts Agony over the Doom (WizardXeze, 5 December 2026).

use forever_engine::{prepare_json_with, simulate_prepared, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

const WARLOCK: &str = "fixtures/mage/prepared-v2/production-affliction-warlock-wrack.request.json";

const BANE_OF_AGONY: i64 = 11713;
const BANE_OF_DOOM: i64 = 603;
const SHADOW_BOLT: i64 = 25307;

/// Three targets for 40 seconds, under a minute so Doom never deals its hit and fades: Doom on
/// the current target, then a multidot of Agony, then Shadow Bolt.
fn request(seed: u32) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(WARLOCK);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let target = request["encounter"]["targets"][0].clone();
    request["encounter"]["targets"] = Value::Array(vec![target; 3]);
    request["encounter"]["duration"] = json!(40);
    request["encounter"]["durationVariation"] = json!(0);
    request["raid"]["parties"][0]["players"][0]["rotation"] = json!({
        "type": "TypeAPL",
        "priorityList": [
            {"action": {
                "castSpell": {"spellId": {"spellId": BANE_OF_DOOM}},
                "condition": {"not": {"val": {"dotIsActive": {"spellId": {"spellId": BANE_OF_DOOM}}}}}
            }},
            {"action": {"multidot": {
                "spellId": {"spellId": BANE_OF_AGONY},
                "maxDots": 5,
                "maxOverlap": {"const": {"val": "0ms"}}
            }}},
            {"action": {"castSpell": {"spellId": {"spellId": SHADOW_BOLT}}}}
        ]
    });
    request["simOptions"]["iterations"] = json!(1);
    request["simOptions"]["debugFirstIteration"] = json!(true);
    request["simOptions"]["randomSeed"] = json!(seed.to_string());
    request
}

fn log(seed: u32, rules: Rules) -> String {
    let prepared = prepare_json_with(request(seed).to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"));
    let prepared = serde_json::from_value(prepared).unwrap();
    let report = simulate_prepared(&prepared).unwrap();
    report.result["logs"].as_str().unwrap().to_string()
}

/// The targets, by log name, that gain or lose the aura of `spell`, in order: `(time, target)`.
fn aura_events(log: &str, event: &str, spell: i64) -> Vec<(f64, String)> {
    let needle = format!("Aura {event}: {{SpellID: {spell}}}");
    log.lines()
        .filter(|line| line.contains(&needle))
        .map(|line| {
            let time = line[1..line.find(']').unwrap()].parse().unwrap();
            let start = line.find("[Target").expect("a target holds it") + 1;
            let end = start + line[start..].find(']').unwrap();
            (time, line[start..end].to_string())
        })
        .collect()
}

/// Doom fading before the fight ends, which every aura does at 40 seconds.
fn faded_before_the_end(log: &str) -> Vec<(f64, String)> {
    let mut faded = aura_events(log, "faded", BANE_OF_DOOM);
    faded.retain(|(time, _)| *time < 40.0);
    faded
}

#[test]
fn a_multidot_of_agony_keeps_doom_on_its_target() {
    let mut doomed = 0;
    for seed in 1..=6 {
        let log = log(seed, Rules::Forever);
        let doom = aura_events(&log, "gained", BANE_OF_DOOM);
        let agony = aura_events(&log, "gained", BANE_OF_AGONY);
        // Doom lasts a minute, longer than the fight: it fades only as the fight ends.
        assert!(faded_before_the_end(&log).is_empty(), "seed {seed}");
        if let Some((_, target)) = doom.first() {
            doomed += 1;
            assert_eq!(target, "Target 1", "seed {seed}");
            let landed = doom[0].0;
            assert!(
                !agony
                    .iter()
                    .any(|(time, on)| on == target && *time >= landed),
                "seed {seed}: Agony over Doom {agony:?}"
            );
        }
        // The other targets carry Agony.
        for other in ["Target 2", "Target 3"] {
            assert!(
                agony.iter().any(|(_, on)| on == other),
                "seed {seed}: no Agony on {other}: {agony:?}"
            );
        }
    }
    assert!(doomed > 0, "Doom never landed");
}

#[test]
fn a_cast_that_names_the_doomed_target_still_replaces_doom() {
    // One bane per target: Agony cast on the current target fades the Doom there in both rule
    // sets; only a multidot passes over it.
    for seed in 1..=6 {
        let mut request = request(seed);
        request["raid"]["parties"][0]["players"][0]["rotation"]["priorityList"][1] = json!({
            "action": {
                "castSpell": {"spellId": {"spellId": BANE_OF_AGONY}},
                "condition": {"not": {"val": {"dotIsActive": {"spellId": {"spellId": BANE_OF_AGONY}}}}}
            }
        });
        let prepared = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
            .unwrap_or_else(|err| panic!("{err:?}"));
        let report = simulate_prepared(&serde_json::from_value(prepared).unwrap()).unwrap();
        let log = report.result["logs"].as_str().unwrap();
        if aura_events(log, "gained", BANE_OF_DOOM).is_empty() {
            continue;
        }
        let faded = faded_before_the_end(log);
        let agony = aura_events(log, "gained", BANE_OF_AGONY);
        assert_eq!(faded.len(), 1, "seed {seed}");
        assert!(
            agony.contains(&faded[0]),
            "seed {seed}: {faded:?} {agony:?}"
        );
        return;
    }
    panic!("Doom never landed");
}

#[test]
fn the_go_reference_multidot_casts_agony_over_doom() {
    for seed in 1..=6 {
        let log = log(seed, Rules::GoReference);
        if aura_events(&log, "gained", BANE_OF_DOOM).is_empty() {
            continue;
        }
        // Agony lands on the Doomed target and fades the Doom at once.
        let faded = faded_before_the_end(&log);
        let agony = aura_events(&log, "gained", BANE_OF_AGONY);
        assert_eq!(faded.len(), 1, "seed {seed}");
        assert!(
            agony.contains(&faded[0]),
            "seed {seed}: {faded:?} {agony:?}"
        );
        return;
    }
    panic!("Doom never landed");
}
