//! The raid's judgements stay on the main target under Forever's rules. One paladin keeps one
//! judgement up at a time, on the boss, so an AoE fight's adds carry none: a Multi-Shot or
//! Arcane Explosion hit on an add restores no Judgement of Wisdom mana, and Consecration on an
//! add takes no Judgement of the Crusader holy damage (Bae, Discord, 6 December 2026). Before,
//! every target of a 3 or 5 target board carried every raid debuff, the judgements included.
//!
//! The requests are the live 3 target (cleave) board requests of 7 and 8 December 2026 for
//! Marksmanship turret and Retribution, whose raids judge Wisdom and the Crusader.

use forever_engine::{prepare_json_with, simulate_prepared, Rules};
use serde_json::{json, Value};
use std::{fs, path::Path};

const JUDGEMENT_OF_WISDOM: i64 = 20355;

fn request(spec: &str, iterations: u32) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "fixtures/judgements-main-target-20261209/{spec}.cleave.request.json"
    ));
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(iterations);
    request["simOptions"]["debugFirstIteration"] = json!(false);
    request
}

fn prepared(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err:?}"))
}

fn player(prepared: Value) -> Value {
    let prepared = serde_json::from_value(prepared).unwrap();
    let result = simulate_prepared(&prepared).unwrap().result;
    result["raidMetrics"]["parties"][0]["players"][0].clone()
}

/// The mana Judgement of Wisdom returned to the player over the run.
fn judgement_mana(player: &Value) -> f64 {
    player["resources"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|resource| resource["id"]["spellId"].as_i64() == Some(JUDGEMENT_OF_WISDOM))
        .map(|resource| resource["gain"].as_f64().unwrap())
        .sum()
}

/// Forever's judgements are marked for the main target, and the target names the Crusader's
/// holy spell damage the others go without; the reference's are not.
#[test]
fn forever_marks_the_raid_judgements_main_target_only() {
    let mut request = request("marksmanship-hunter-turret", 1);
    request["raid"]["debuffs"]["judgementOfTheCrusader"] = json!(true);
    let forever = prepared(&request, Rules::Forever);
    let wisdom = forever["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "judgement_of_wisdom")
        .expect("the raid's Judgement of Wisdom");
    assert_eq!(wisdom["main_target_only"], json!(true));
    let holy = forever["target"]["pseudo_stats"]["school_bonus_spell_damage"]["holy"]
        .as_f64()
        .unwrap();
    assert!(holy > 0.0);
    assert_eq!(
        forever["target"]["main_target_holy_spell_damage"],
        json!(holy)
    );

    let reference = prepared(&request, Rules::GoReference);
    assert!(reference["effects"]
        .as_array()
        .unwrap()
        .iter()
        .all(|effect| effect.get("main_target_only").is_none()));
    assert!(reference["target"]
        .get("main_target_holy_spell_damage")
        .is_none());
}

/// On three targets the Multi-Shots that land on the adds stop paying: the same fight with the
/// judgement on every target returns far more mana.
#[test]
fn only_hits_on_the_main_target_restore_mana() {
    let main_only = prepared(&request("marksmanship-hunter-turret", 100), Rules::Forever);
    let mut everywhere = main_only.clone();
    for effect in everywhere["effects"].as_array_mut().unwrap() {
        if effect["kind"] == "judgement_of_wisdom" {
            effect.as_object_mut().unwrap().remove("main_target_only");
        }
    }
    let main_only = judgement_mana(&player(main_only));
    let everywhere = judgement_mana(&player(everywhere));
    assert!(main_only > 0.0);
    assert!(
        main_only < everywhere * 0.8,
        "{main_only} mana on the main target only against {everywhere} on every target"
    );
}

/// Retribution's Consecration on the adds goes without the Crusader's holy spell damage.
#[test]
fn the_adds_take_no_crusader_holy_damage() {
    let main_only = prepared(&request("retribution-paladin", 100), Rules::Forever);
    let mut everywhere = main_only.clone();
    everywhere["target"]
        .as_object_mut()
        .unwrap()
        .remove("main_target_holy_spell_damage");
    let dps = |player: Value| player["dps"]["avg"].as_f64().unwrap();
    let (main_only, everywhere) = (dps(player(main_only)), dps(player(everywhere)));
    assert!(
        main_only < everywhere * 0.995,
        "{main_only} DPS with the Crusader on the main target only against {everywhere}"
    );
}
