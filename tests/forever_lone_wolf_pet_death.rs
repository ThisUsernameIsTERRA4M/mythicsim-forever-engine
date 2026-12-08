//! A Hunter who keeps the pet with Lone Wolf talented, and whose pet dies part way through the
//! fight (Fliyin, MythicSim Discord #hunter, 7 December 2026: one point in Lone Wolf as insurance
//! for a dead pet).
//!
//! The live client: Lone Wolf (415370) is "15% increased damage with all attacks while you do not
//! have an active pet" since hotfix push 114597, and the pet carries an owner aura, Lone Wolf
//! 415372 (APPLY_AREA_AURA_OWNER, 100 yards, no duration), that takes the bonus back while it
//! lives; every hotfix moved the two together. Focused Fire (1223755) is 2% "while your pet is
//! active". So while the pet lives Lone Wolf adds nothing, and once it dies Lone Wolf begins and
//! Focused Fire ends. The pet's death is `pet_uptime`, the share of each fight it lives.
//!
//! The request is the live Marksmanship board request of 4 December 2026 with Focused Fire's two
//! points from Survival.

use forever_engine::contracts::prepared_v2::PreparedV2;
use forever_engine::{prepare_json_with, simulate_prepared, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

/// 5/31/15 with Lone Wolf, moved to 7/31/13 with Focused Fire 2/2.
const LONE_WOLF_FOCUSED_FIRE: &str = "502-0053252011501051-50320003";

fn request(pet: &str, uptime: f64) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/hunter-tuning-20261204/marksmanship-hunter.request.json");
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let player = &mut request["raid"]["parties"][0]["players"][0];
    player["talentsString"] = json!(LONE_WOLF_FOCUSED_FIRE);
    let options = &mut player["hunter"]["options"]["classOptions"];
    options["petType"] = json!(pet);
    options["petUptime"] = json!(uptime);
    request
}

fn prepare(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

fn hunter_pet(prepared: &Value) -> &Value {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "hunter_pet")
        .expect("the hunter_pet effect")
}

/// The Hunter's damage done multiplier at the pull.
fn damage_multiplier(prepared: &Value) -> f64 {
    prepared["player"]["pseudo_stats"]["damage_dealt_multiplier"]
        .as_f64()
        .unwrap()
}

/// Lone Wolf idles beside a living pet: the Hunter keeps only Focused Fire, and a pet that lives
/// the whole fight carries nothing for its death, so the contract is the one a pet always had.
#[test]
fn a_kept_pet_idles_lone_wolf() {
    let petless = prepare(&request("PetNone", 1.0), Rules::Forever);
    let kept = prepare(&request("Cat", 1.0), Rules::Forever);
    let ratio = damage_multiplier(&petless) / damage_multiplier(&kept);
    // Petless: Lone Wolf's 15%. Kept: Focused Fire's 2%.
    assert!((ratio - 1.15 / 1.02).abs() < 1e-12, "{ratio}");
    assert!(hunter_pet(&kept).get("owner_damage_at_death").is_none());
}

/// A pet that dies part way through carries Lone Wolf's bonus over Focused Fire's for its
/// death; the reference's rules change nothing at the death.
#[test]
fn a_dying_pet_hands_over_to_lone_wolf() {
    let dies = prepare(&request("Cat", 0.5), Rules::Forever);
    let at_death = hunter_pet(&dies)["owner_damage_at_death"].as_f64().unwrap();
    assert!((at_death - 1.15 / 1.02).abs() < 1e-12, "{at_death}");
    let kept = prepare(&request("Cat", 1.0), Rules::Forever);
    assert_eq!(damage_multiplier(&dies), damage_multiplier(&kept));

    // The reference's item table lacks the Forever items this request wears.
    let mut request = request("Cat", 0.5);
    for item in request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap()
    {
        if item["id"].as_i64().is_some_and(|id| id > 200_000) {
            *item = json!({});
        }
    }
    let reference = prepare(&request, Rules::GoReference);
    assert!(hunter_pet(&reference)
        .get("owner_damage_at_death")
        .is_none());
}

/// One fight with no variation and its log.
fn first_fight_log(mut prepared: Value) -> String {
    prepared["sim"]["iterations"] = json!(1);
    prepared["sim"]["debug_first_iteration"] = json!(true);
    let prepared: PreparedV2 = serde_json::from_value(prepared).unwrap();
    simulate_prepared(&prepared).unwrap().result["logs"]
        .as_str()
        .unwrap()
        .to_string()
}

/// The Hunter's own hits as (time, ability, attacker multiplier): each DEBUG line's damage after
/// the attacker's modifiers over its base damage.
fn hunter_multipliers(log: &str) -> Vec<(f64, String, f64)> {
    let field = |line: &str, name: &str| -> Option<f64> {
        let rest = line.split(name).nth(1)?;
        rest.split(',').next()?.trim().parse().ok()
    };
    log.lines()
        .filter(|line| line.contains("(#1)] [Target 1]") && line.contains("[DEBUG]"))
        .filter_map(|line| {
            let time: f64 = line
                .split(']')
                .next()?
                .trim_start_matches('[')
                .parse()
                .ok()?;
            let ability = line.split('{').nth(1)?.split('}').next()?.to_string();
            let base = field(line, "BaseDamage:")?;
            let after = field(line, "AfterAttackerMods:")?;
            (base > 0.0).then(|| (time, ability, after / base))
        })
        .collect()
}

/// In one fight each of the Hunter's abilities hits with one attacker multiplier while the pet
/// lives and with Lone Wolf's 15% over Focused Fire's 2% more once it dies: the bonus starts
/// exactly when the pet goes. A petless Hunter has the second from the pull, and a kept pet the
/// first for the whole fight.
#[test]
fn lone_wolf_starts_when_the_pet_dies() {
    let fight = |pet: &str, uptime: f64| {
        let mut request = request(pet, uptime);
        request["encounter"]["durationVariation"] = json!(0);
        request["simOptions"]["randomSeed"] = json!("7");
        first_fight_log(prepare(&request, Rules::Forever))
    };
    let log = fight("Cat", 0.5);
    let death = log
        .lines()
        .find(|line| line.contains("Pet dismissed"))
        .and_then(|line| {
            line.split(']')
                .next()?
                .trim_start_matches('[')
                .parse::<f64>()
                .ok()
        })
        .expect("the pet's death in the log");
    assert!((60.0..62.0).contains(&death), "{death}");

    // The log rounds damage to a tenth, so a multiplier is good to about 0.2%.
    let close = |a: f64, b: f64| (a / b - 1.0).abs() < 2e-3;
    let by_ability = |log: &str, keep: &dyn Fn(f64) -> bool| {
        let mut out = std::collections::BTreeMap::<String, f64>::new();
        for (time, ability, multiplier) in hunter_multipliers(log) {
            if keep(time) {
                out.entry(ability).or_insert(multiplier);
            }
        }
        out
    };
    let before = by_ability(&log, &|time| time < death);
    let after = by_ability(&log, &|time| time > death);
    let kept = by_ability(&fight("Cat", 1.0), &|_| true);
    let petless = by_ability(&fight("PetNone", 1.0), &|_| true);
    let mut compared = 0;
    for (ability, a) in &after {
        let Some(b) = before.get(ability) else {
            continue;
        };
        assert!(close(a / b, 1.15 / 1.02), "{ability}: {b} then {a}");
        assert!(
            close(*b, kept[ability]),
            "{ability}: {b} against kept {}",
            kept[ability]
        );
        assert!(
            close(*a, petless[ability]),
            "{ability}: {a} against petless {}",
            petless[ability]
        );
        compared += 1;
    }
    assert!(
        compared >= 4,
        "{compared} abilities on both sides of the death"
    );
    // Within each side every hit of an ability has the same multiplier.
    for (time, ability, multiplier) in hunter_multipliers(&log) {
        let side = if time < death {
            &before
        } else if time > death {
            &after
        } else {
            continue;
        };
        assert!(
            close(multiplier, side[&ability]),
            "{ability} at {time}: {multiplier}"
        );
    }
}
