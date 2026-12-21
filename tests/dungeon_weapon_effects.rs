//! Forever 1.60.1.71542, main-hand dungeon weapons. See docs/mechanics.md.
use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};

const PRIEST: &str = include_str!("../fixtures/forever-gaps/shadow-priest-chastise.request.json");
const WARRIOR: &str =
    include_str!("../fixtures/forever-gaps/dps-warrior-greathelm-of-the-colossus.request.json");
const SHAMAN: &str =
    include_str!("../fixtures/forever-gaps/elemental-shaman-the-elements.request.json");

fn equip(fixture: &str, original: i32, item: i32) -> Value {
    let mut request: Value = serde_json::from_str(fixture).unwrap();
    let gear = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap();
    let main = gear.iter_mut().find(|s| s["id"] == original).unwrap();
    *main = json!({"id":item});
    request
}

fn prepare(request: &Value) -> Value {
    let v = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    assert_eq!(v["unrepresented"], json!([]));
    v
}

fn simulate(v: &Value) -> Value {
    let p: PreparedV2 = serde_json::from_value(v.clone()).unwrap();
    check_prepared(&p).unwrap();
    simulate_prepared(&p).unwrap().result["raidMetrics"]["parties"][0]["players"][0].clone()
}

fn effect(p: &Value, spell: i32) -> &Value {
    let spells = &p["player"]["spells"];
    p["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| {
            e["kind"] == "spell_data_damage_proc"
                && spells[e["spell"].as_u64().unwrap() as usize]["action_id"]["spell_id"] == spell
        })
        .unwrap_or_else(|| panic!("missing item proc {spell}"))
}

fn action(player: &Value, spell: i32) -> &Value {
    &player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["id"]["spellId"] == spell)
        .expect("proc fired")["targets"][0]
}

fn proc_spell<'a>(p: &'a Value, e: &Value) -> &'a Value {
    &p["player"]["spells"][e["spell"].as_u64().unwrap() as usize]
}

fn triggers(p: &Value, e: &Value, name: &str) -> bool {
    let mut found = false;
    for (i, spell) in p["player"]["spells"].as_array().unwrap().iter().enumerate() {
        if spell["class_spell"] == name {
            found = true;
            if e["trigger_spells"].as_array().unwrap().contains(&json!(i)) {
                return true;
            }
        }
    }
    assert!(found, "missing spell {name}");
    false
}

fn count(a: &Value, key: &str) -> f64 {
    a[key].as_f64().unwrap_or_default()
}

#[test]
fn demonfork_drains_and_heals() {
    let p = prepare(&equip(WARRIOR, 12940, 12621));
    let e = effect(&p, 16603);
    assert_eq!(e["landed_only"], true);
    assert_eq!(e["periodic"]["tick_base"], 10.0);
    assert_eq!(e["periodic"]["leech"], true);
    assert_eq!(e["periodic"]["application"], "magic_hit");
    assert_eq!(e["periodic"]["with_direct"], false);
    let drain = proc_spell(&p, e);
    assert_eq!(drain["school"], 32);
    assert_eq!(drain["dot"]["base_tick_count"], 5);
    assert_eq!(drain["dot"]["base_tick_length_ns"], 1_000_000_000);
    assert!(triggers(&p, e, "bloodthirst"));
    assert!(!triggers(&p, e, "whirlwind_off_hand"));
    let mut white = false;
    for chance in e["chances"].as_array().unwrap() {
        assert!((chance["chance"].as_f64().unwrap() - 3.85 * 2.8 / 60.0).abs() < 1e-9);
        let id = &p["player"]["spells"][chance["spell"].as_u64().unwrap() as usize]["action_id"];
        if id["other_id"] == "OtherActionAttack" {
            assert_ne!(id["tag"], 2);
            white |= id["tag"] == 1;
        }
    }
    assert!(white);

    let player = simulate(&p);
    let dot = action(&player, 16603);
    assert!(count(dot, "misses") > 0.0);
    assert!(count(dot, "ticks") > 0.0);
    assert!(count(dot, "ticks") < 5.0 * count(dot, "hits"));
    assert_eq!(dot["damage"], dot["tickDamage"]);
    let hp = player["resources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["type"] == "ResourceTypeHealth" && r["id"]["spellId"] == 16603)
        .expect("drain heals the wearer");
    assert_eq!(count(hp, "events"), count(dot, "ticks"));
    assert!((count(hp, "gain") - count(dot, "damage")).abs() < 1e-6);
    assert!(count(hp, "actualGain") <= count(hp, "gain"));
}

#[test]
fn firehammer_rolls_on_landed_harmful_spells() {
    for (fixture, main) in [(PRIEST, 20220), (SHAMAN, 272683)] {
        let p = prepare(&equip(fixture, main, 9419));
        let e = effect(&p, 18083);
        assert_eq!(e["average"], 77.0);
        assert!((e["variance"].as_f64().unwrap() - 1.0 / 3.0).abs() < 1e-6);
        assert_eq!(e["can_crit"], true);
        assert_eq!(proc_spell(&p, e)["school"], 4);
        assert_eq!(e["cast_time_ppm"], 2.0);
        assert_eq!(e["landed_only"], true);
        assert_ne!(e["casts"], true);
        assert_ne!(e["ticks"], true);
        assert_eq!(e["require_damage"], false);
        let aura = p["player"]["auras"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["label"] == e["trigger_aura"])
            .unwrap();
        assert_eq!(aura["icd"]["duration_ns"], 100_000_000);
        assert_eq!(aura["callbacks"], json!(["on_reset", "on_spell_hit_dealt"]));
        if main == 272683 {
            assert!(triggers(&p, e, "lightning_bolt"));
            assert!(!triggers(&p, e, "lightning_bolt_overload"));
            assert!(!triggers(&p, e, "chain_lightning_overload"));
        } else {
            assert!(triggers(&p, e, "shadow_word_pain"));
            assert!(triggers(&p, e, "mind_blast"));
        }
        let player = simulate(&p);
        let bolt = action(&player, 18083);
        assert!(count(bolt, "damage") > 0.0);
        assert!(count(bolt, "crits") > 0.0);
        assert!(count(bolt, "misses") > 0.0);
    }
}

/// Force eligible rolls to succeed. Count Firebolt attempts, including its own
/// misses. Shadow Word: Pain rolls once on application, never on its ticks.
#[test]
fn firehammer_skips_misses_and_periodic_ticks() {
    let mut p = prepare(&equip(PRIEST, 20220, 9419));
    let pain = p["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .position(|s| s["action_id"]["spell_id"] == 10894)
        .unwrap();
    let e = p["effects"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|e| e["cast_time_ppm"] == 2.0)
        .unwrap();
    e["trigger_spells"] = json!([pain]);
    e["cast_time_ppm"] = json!(60.0);
    let player = simulate(&p);
    let pain = action(&player, 10894);
    let bolt = action(&player, 18083);
    assert!(count(pain, "misses") > 0.0);
    assert!(count(pain, "ticks") > count(pain, "casts"));
    assert_eq!(
        count(bolt, "hits") + count(bolt, "crits") + count(bolt, "misses"),
        count(pain, "casts") - count(pain, "misses")
    );
}

#[test]
fn reference_rules_are_unchanged() {
    for (fixture, main, item, aura) in [
        (PRIEST, 20220, 9419, "Galgann's Firehammer"),
        (
            include_str!("../fixtures/forever-gaps/dps-warrior-pummel.request.json"),
            11684,
            12621,
            "Demonfork",
        ),
    ] {
        // Strip other Forever items that the pinned reference cannot resolve.
        let mut request = equip(fixture, main, item);
        request["raid"]["parties"][0]["players"][0]["equipment"]["items"] = json!([{"id": item}]);
        let p =
            prepare_json_with(request.to_string().as_bytes(), "rust", Rules::GoReference).unwrap();
        assert!(!p["effects"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["trigger_aura"] == aura));
    }
}
