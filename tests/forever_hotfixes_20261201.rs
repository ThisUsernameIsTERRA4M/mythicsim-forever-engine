//! Blizzard's WoW Forever hotfixes of 1 December 2026 under Forever's rules. The Go reference
//! keeps the behaviour before them.
//!
//! - "Stamina now provides 15 health per point (was 10 health per point) of Stamina above 20
//!   points of Stamina."
//! - "Fixed an issue where Blizzard was still rolling for Clearcasting activations at lower ranks
//!   and rolling twice on max rank." A cast rolls once, however many enemies it hits, at the share
//!   of the talent's chance its rank keeps for its level.
//! - "Fingers of Frost no longer rolls 1 time for every target struck by an Area of Effect. It
//!   now rolls 1 time per wave of Blizzard."
//! - "Fixed an issue where succubus and incubus were not getting the correct spell critical
//!   strike chance." A demon mirrors its master's spell crit, with none of its own.

use forever_engine::{
    contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn read(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn prepare(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

fn effect<'a>(prepared: &'a Value, kind: &str) -> &'a Value {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == kind)
        .unwrap_or_else(|| panic!("no {kind} effect"))
}

fn stat(stats: &Value, name: &str) -> f64 {
    stats[name]
        .as_f64()
        .unwrap_or_else(|| panic!("no {name} in {stats}"))
}

/// The first fight's log lines of a request under Forever's rules.
fn first_fight(request: &Value) -> Vec<String> {
    first_fight_prepared(prepare(request, Rules::Forever))
}

fn time(line: &str) -> &str {
    &line[..line.find(']').unwrap()]
}

fn gained(line: &str, aura: &str) -> bool {
    line.contains(aura) && (line.contains("Aura gained") || line.contains("Aura refreshed"))
}

/// The Frost fixture with `talents`, in client 1.60.1.70707's order for Forever's rules and Go's
/// for the reference.
fn frost(talents: &str) -> Value {
    let mut request = read("tests/classes/mage/prepare/frost.request.json");
    request["raid"]["parties"][0]["players"][0]["talentsString"] = json!(talents);
    request
}

#[test]
fn stamina_gives_fifteen_health_a_point_above_twenty() {
    let forever = prepare(
        &frost("05020520300030053--0535020001013012"),
        Rules::Forever,
    );
    let reference = prepare(
        &frost("050220500300030053--0535020001013012"),
        Rules::GoReference,
    );
    let stamina = stat(&forever["player"]["stats"], "Stamina");
    assert_eq!(stamina, stat(&reference["player"]["stats"], "Stamina"));
    assert!(stamina > 20.0);
    let health = |prepared: &Value| stat(&prepared["player"]["stats"], "Health");
    assert!(
        (health(&forever) - health(&reference) - 5.0 * (stamina - 20.0)).abs() < 1e-6,
        "{} against {} at {stamina} Stamina",
        health(&forever),
        health(&reference)
    );
}

/// The Arcane board's request casting nothing but `spell_id` against `targets` copies of its
/// target for ten minutes.
fn arcane(spell_id: u32, targets: usize, seed: u64) -> Value {
    let mut request = read("fixtures/dev-notes-20261102/arcane-mage.request.json");
    request["raid"]["parties"][0]["players"][0]["rotation"] = json!({
        "type": "TypeAPL",
        "priorityList": [{"action": {"castSpell": {"spellId": {"spellId": spell_id}}}}],
    });
    let target = request["encounter"]["targets"][0].clone();
    request["encounter"]["targets"] = Value::Array(vec![target; targets]);
    request["encounter"]["duration"] = 600.into();
    request["encounter"]["durationVariation"] = 0.into();
    request["simOptions"]["randomSeed"] = seed.to_string().into();
    request["simOptions"]["debugFirstIteration"] = true.into();
    request["simOptions"]["iterations"] = 1.into();
    request
}

/// Rank 1 (spell level 20) and 2 (28) keep none of the chance at level 60, rank 3 (36) two
/// fifths, rank 4 (44) four fifths and ranks 5 (52) and 6 (60) all of it.
#[test]
fn blizzard_ranks_keep_their_level_share_of_arcane_concentration() {
    let request = arcane(10187, 1, 1);
    let forever = prepare(&request, Rules::Forever);
    assert_eq!(
        effect(&forever, "arcane_concentration")["blizzard_shares"],
        json!([
            {"spell_id": 10, "share": 0.0},
            {"spell_id": 6141, "share": 0.0},
            {"spell_id": 8427, "share": 0.4},
            {"spell_id": 10185, "share": 0.8},
            {"spell_id": 10186, "share": 1.0},
            {"spell_id": 10187, "share": 1.0},
        ])
    );
}

/// The first fight's log lines of a prepared request, without the damage breakdowns.
fn first_fight_prepared(prepared: Value) -> Vec<String> {
    let typed: PreparedV2 = serde_json::from_value(prepared).unwrap();
    let report = simulate_prepared(&typed).unwrap();
    report.result["logs"]
        .as_str()
        .unwrap()
        .lines()
        .filter(|line| !line.contains("[DEBUG]"))
        .map(str::to_string)
        .collect()
}

/// Clearcasting gains and Blizzard casts over five seeded ten-minute fights of nothing but
/// Blizzard's top rank on three enemies, with the rank's share set to `share`. A level 60 mage
/// casts no lower rank, so a share under 1 stands for one.
fn blizzard_clearcasting(share: f64) -> (usize, usize, f64) {
    let spell_id = 10187;
    let (mut casts, mut gains, mut chance) = (0, 0, 0.0);
    for seed in 1..=5u64 {
        let mut prepared = prepare(&arcane(spell_id, 3, seed), Rules::Forever);
        let effects = prepared["effects"].as_array_mut().unwrap();
        let concentration = effects
            .iter_mut()
            .find(|effect| effect["kind"] == "arcane_concentration")
            .unwrap();
        chance = concentration["proc_chance"].as_f64().unwrap();
        for rank in concentration["blizzard_shares"].as_array_mut().unwrap() {
            if rank["spell_id"] == spell_id {
                rank["share"] = json!(share);
            }
        }
        let lines = first_fight_prepared(prepared);
        casts += lines
            .iter()
            .filter(|line| line.contains(&format!("Casting {{SpellID: {spell_id}}}")))
            .count();
        gains += lines
            .iter()
            .filter(|line| gained(line, "SpellID: 12536}"))
            .count();
    }
    (casts, gains, chance)
}

/// The top rank's cast on three enemies gains Clearcasting at about the talent's chance, well
/// under the 27% a roll on each enemy gave.
#[test]
fn a_blizzard_cast_rolls_once_however_many_enemies_it_hits() {
    let (casts, gains, chance) = blizzard_clearcasting(1.0);
    assert!(casts > 50, "only {casts} casts");
    let rate = gains as f64 / casts as f64;
    assert!(
        rate > chance / 2.0 && rate < chance * 1.5,
        "Clearcasting on {gains} of {casts} casts on three enemies ({rate:.3}), want about {chance}"
    );
}

/// A rank that keeps none of the chance never gains Clearcasting.
#[test]
fn a_blizzard_rank_with_no_share_never_rolls() {
    let (casts, gains, _) = blizzard_clearcasting(0.0);
    assert!(casts > 50, "only {casts} casts");
    assert_eq!(gains, 0, "Clearcasting from {gains} of {casts} casts");
}

const FINGERS_OF_FROST: &str = "SpellID: 400669}";

/// The Frost fixture with Fingers of Frost and Improved Blizzard 3, channelling Blizzard on three
/// enemies for ten minutes.
fn frost_blizzard(seed: u64) -> Value {
    let mut request = frost("05020520300030053--0535020031013012");
    let player = &mut request["raid"]["parties"][0]["players"][0];
    player["rotation"] = json!({
        "type": "TypeAPL",
        "priorityList": [{"action": {"castSpell": {"spellId": {"spellId": 10187}}}}],
    });
    let target = request["encounter"]["targets"][0].clone();
    request["encounter"]["targets"] = Value::Array(vec![target; 3]);
    request["encounter"]["duration"] = 600.into();
    request["encounter"]["durationVariation"] = 0.into();
    request["simOptions"]["randomSeed"] = seed.to_string().into();
    request["simOptions"]["debugFirstIteration"] = true.into();
    request["simOptions"]["iterations"] = 1.into();
    request
}

/// Each Blizzard wave chills every enemy it lands on, and the chills of one wave roll Fingers of
/// Frost once: never two gains at one time, and gains at about the talent's chance of the waves.
#[test]
fn fingers_of_frost_rolls_once_per_blizzard_wave() {
    let (mut waves, mut gains, mut chance) = (0, 0, 0.0);
    for seed in 1..=5u64 {
        let request = frost_blizzard(seed);
        let prepared = prepare(&request, Rules::Forever);
        let fingers = effect(&prepared, "fingers_of_frost");
        assert_eq!(fingers["once_per_wave"], json!(true));
        chance = fingers["proc_chance"].as_f64().unwrap();
        let lines = first_fight(&request);
        // A wave is a Blizzard period's tick spell, which chills the enemies it lands on.
        let mut wave_times: Vec<&str> = lines
            .iter()
            .filter(|line| line.contains("Completed cast {SpellID: 1279949}"))
            .map(|line| time(line))
            .collect();
        wave_times.dedup();
        waves += wave_times.len();
        let gain_times: Vec<&str> = lines
            .iter()
            .filter(|line| gained(line, FINGERS_OF_FROST))
            .map(|line| time(line))
            .collect();
        let mut distinct = gain_times.clone();
        distinct.dedup();
        assert_eq!(
            distinct.len(),
            gain_times.len(),
            "seed {seed}: {gain_times:?}"
        );
        gains += gain_times.len();
    }
    assert!(waves > 200, "only {waves} waves");
    let rate = gains as f64 / waves as f64;
    assert!(
        rate > chance / 2.0 && rate < chance * 1.5,
        "Fingers of Frost on {gains} of {waves} waves on three enemies ({rate:.3}), want about \
         {chance}"
    );
}

/// The reference still rolls each chilled enemy.
#[test]
fn the_reference_rolls_fingers_of_frost_on_each_enemy() {
    let mut request = frost_blizzard(1);
    request["raid"]["parties"][0]["players"][0]["talentsString"] =
        json!("050220500300030053--0535020031013012");
    let prepared = prepare(&request, Rules::GoReference);
    assert!(effect(&prepared, "fingers_of_frost")
        .get("once_per_wave")
        .is_none());
}

/// The Succubus' spell crit is her master's, under Forever's rules; the reference adds 6.2% of her
/// own.
#[test]
fn the_succubus_mirrors_her_masters_spell_crit() {
    let request = read("tests/classes/warlock/prepare/affliction-succubus.request.json");
    let succubus = |prepared: &Value| -> f64 {
        let pet = prepared["pets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|pet| pet["name"] == "Succubus")
            .expect("a Succubus")
            .clone();
        stat(&pet["stats"], "SpellCritPercent")
    };
    let forever = prepare(&request, Rules::Forever);
    let master = stat(&forever["player"]["stats"], "SpellCritPercent");
    assert!(master > 0.0);
    assert!(
        (succubus(&forever) - master).abs() < 1e-9,
        "{} against {master}",
        succubus(&forever)
    );
    let reference = prepare(&request, Rules::GoReference);
    let master = stat(&reference["player"]["stats"], "SpellCritPercent");
    assert!((succubus(&reference) - master - 6.2).abs() < 1e-9);
}
