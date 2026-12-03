//! The Felhunter's Demonic Sacrifice under Forever's rules (3 December 2026). Forever's
//! Demonic Sacrifice tooltip (18788): "Imp: Increases your Shadow damage by 15%. Voidwalker:
//! Restores 2% of your total Mana every 4 sec. Succubus/Incubus: Increases your Fire damage by
//! 15%. Felhunter: Restores 3% of your total Health every 4 sec." Fel Stamina (18790) is the
//! Felhunter's buff, client row aura 20, 3 every 4,000 ms. The engine left the Felhunter's
//! sacrifice out; under Hellfire's health floor the health keeps Hellfire channelling (a
//! Warlock asked for it on Discord, WizardXeze, 3 December). The reference sacrifices nothing.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const DEMONOLOGY_AOE: &str =
    "fixtures/forever-gaps/demonology-warlock-aoe-board-20261203.request.json";
const AFFLICTION_AOE: &str =
    "fixtures/forever-gaps/affliction-warlock-aoe-board-20261203.request.json";

fn request(path: &str, iterations: i64, duration: i64) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(iterations);
    request["encounter"]["duration"] = json!(duration);
    request
}

fn class_options(request: &mut Value) -> &mut Value {
    &mut request["raid"]["parties"][0]["players"][0]["warlock"]["options"]["classOptions"]
}

fn prepared(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"))
}

fn fel_stamina(prepared: &Value) -> Option<&Value> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "fel_stamina")
}

/// The simulated result's player and its Hellfire casts a fight.
fn simulate(value: &Value, iterations: f64) -> (Value, f64) {
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    let player = result["raidMetrics"]["parties"][0]["players"][0].clone();
    let casts: f64 = player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"]["spellId"] == 11684)
        .flat_map(|action| action["targets"].as_array().unwrap().iter())
        .map(|target| target["casts"].as_f64().unwrap_or(0.0))
        .sum();
    (player, casts / iterations)
}

/// Demonology with Demonic Pact: the Felhunter sacrificed before the pull beside the Imp.
/// "None" leaves the option out, so Demonic Pact keeps no sacrifice.
fn demonology(sacrifice: &str, iterations: i64, duration: i64) -> Value {
    let mut request = request(DEMONOLOGY_AOE, iterations, duration);
    if sacrifice == "None" {
        class_options(&mut request)
            .as_object_mut()
            .unwrap()
            .remove("pactSacrifice");
    } else {
        class_options(&mut request)["pactSacrifice"] = json!(sacrifice);
    }
    request
}

#[test]
fn the_felhunters_sacrifice_restores_three_percent_health_every_four_seconds() {
    let value = prepared(&demonology("Felhunter", 20, 60), Rules::Forever);
    let effect = fel_stamina(&value).expect("Fel Stamina");
    assert_eq!(effect["spell_id"], 18790);
    assert_eq!(effect["health_fraction"], 0.03);
    assert_eq!(effect["period_ns"], 4_000_000_000_i64);
    assert_eq!(effect["aura"], "Demonic Sacrifice");
}

#[test]
fn the_other_sacrifices_and_the_reference_have_no_fel_stamina() {
    for sacrifice in ["Succubus", "Voidwalker"] {
        let value = prepared(&demonology(sacrifice, 20, 60), Rules::Forever);
        assert!(fel_stamina(&value).is_none(), "{sacrifice}");
    }
    let reference = prepared(&demonology("Felhunter", 20, 60), Rules::GoReference);
    assert!(fel_stamina(&reference).is_none());
}

#[test]
fn affliction_sacrifices_a_summoned_felhunter_for_its_health() {
    let mut request = request(AFFLICTION_AOE, 20, 60);
    class_options(&mut request)["summon"] = json!("Felhunter");
    let value = prepared(&request, Rules::Forever);
    assert!(fel_stamina(&value).is_some());
    simulate(&value, 20.0);
}

/// Under Hellfire's health floor the restored health keeps Hellfire going: on the five target
/// Demonology board request at 60 s the Felhunter's sacrifice casts Hellfire more often than no
/// sacrifice (4.0 against 3.0 casts a fight at 3,000 iterations), and its health metrics gain.
#[test]
fn fel_stamina_keeps_hellfire_channelling() {
    let iterations = 200;
    let (none_player, none) = simulate(
        &prepared(&demonology("None", iterations, 60), Rules::Forever),
        f64::from(iterations as i32),
    );
    let (fel_player, fel) = simulate(
        &prepared(&demonology("Felhunter", iterations, 60), Rules::Forever),
        f64::from(iterations as i32),
    );
    assert!(
        fel > none + 0.5,
        "Hellfire casts a fight: Felhunter {fel}, none {none}"
    );
    let dps = |player: &Value| player["dps"]["avg"].as_f64().unwrap();
    assert!(dps(&fel_player) > dps(&none_player));
    let health_gain: f64 = fel_player["resources"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|resource| resource["id"]["spellId"] == 18790)
        .map(|resource| resource["gain"].as_f64().unwrap_or(0.0))
        .sum();
    assert!(health_gain > 0.0, "{}", fel_player["resources"]);
}
