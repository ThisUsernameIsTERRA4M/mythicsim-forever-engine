//! The level 60 Forever tooltips for Hood of Twisted Renewal and Spaulders of the King's Hunt
//! after the December 14 raid item update. The hood grants 29 healing in total and
//! 10 spell damage. The shoulders' attack power is conditional on the target.
use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};

fn prepare(head: i32, shoulders: i32, target: &str) -> Value {
    let mut request: Value = serde_json::from_str(include_str!(
        "../fixtures/forever-gaps/elemental-shaman-the-elements.request.json"
    ))
    .unwrap();
    let gear = &mut request["raid"]["parties"][0]["players"][0]["equipment"]["items"];
    gear[0] = json!({"id": head});
    gear[2] = json!({"id": shoulders});
    for enemy in request["encounter"]["targets"].as_array_mut().unwrap() {
        enemy["mobType"] = json!(target);
    }
    prepare_json_with(request.to_string().as_bytes(), "raid", Rules::Forever).unwrap()
}

#[test]
fn hood_has_separate_healing_and_spell_damage() {
    let empty = prepare(0, 0, "MobTypeBeast");
    let hood = prepare(278247, 0, "MobTypeBeast");
    for (stat, expected) in [("HealingPower", 29.0), ("SpellDamage", 10.0)] {
        let value = |p: &Value| p["player"]["stats"][stat].as_f64().unwrap();
        assert_eq!(value(&hood) - value(&empty), expected, "{stat}");
    }
}

#[test]
fn kings_hunt_grants_melee_and_ranged_power_only_against_beasts() {
    let bonus = |p: &Value| {
        p["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["kind"] == "mob_type_bonus" && e["aura"] == "Spaulders of the King's Hunt")
            .cloned()
    };
    let effect = bonus(&prepare(0, 278410, "MobTypeBeast")).unwrap();
    assert_eq!(effect["attack_power"], 30.0);
    assert_eq!(effect["ranged_attack_power"], 30.0);
    assert!(bonus(&prepare(0, 278410, "MobTypeMechanical")).is_none());
}
