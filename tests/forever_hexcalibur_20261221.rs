//! Hexcalibur (278661), a two-hand sword of the Forever raids: "Chance on hit: Increases damage
//! and healing done by magical spells and effects by up to 50 for 10 sec." Its client row
//! (1308843) puts 50 damage to the magic schools and 50 healing on the wearer for 10 sec, with no
//! stacks and no rate. Under Forever's rules it procs at the 1.95 a minute its public raid logs
//! show (`shared_items::MEASURED_CHANCE_ON_HIT_PPM`), on the hits the logs show rolling it: white
//! swings, Windfury Totem attacks, the Paladin's melee strikes, Seal of Command, Judgement of
//! Command and Seal of Righteousness, whose hits every weapon proc hears since 21 December 2026
//! (`seals::seal_damage_flags`). Spells do not roll it. Before, the sword was worn without its
//! proc.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

/// A Retribution Paladin wearing the sword with Seal of Righteousness up.
const PALADIN: &str = "fixtures/forever-gaps/retribution-paladin-venomclasp-gauntlets.request.json";

const HEXCALIBUR: i64 = 278661;
const HEXCALIBUR_BUFF: i64 = 1308843;
const ROTCLEAVER_AXE: i64 = 278217;
const SPEED: f64 = 3.4;
const PPM: f64 = 1.95;

fn request(iterations: i64) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(PALADIN);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(iterations);
    request
}

/// The request with the sword in the main hand swapped for another two-hander.
fn wielding(item: i64) -> Value {
    let mut request = request(20);
    let main_hand = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|slot| slot["id"] == HEXCALIBUR)
        .expect("the fixture wields the sword");
    main_hand["id"] = json!(item);
    request
}

fn prepared_with(request: &Value, rules: Rules) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"))
}

fn simulate(value: &Value) -> Value {
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    result["raidMetrics"]["parties"][0]["players"][0].clone()
}

/// The chance on hit effect of the item named `trigger`.
fn proc_effect<'a>(prepared: &'a Value, trigger: &str) -> &'a Value {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["trigger_aura"] == trigger)
        .unwrap_or_else(|| panic!("no chance on hit for {trigger}"))
}

/// What each chance rolls on: the spell's class spell, or the action of a white swing.
fn rolled_on(prepared: &Value, effect: &Value) -> Vec<(String, f64)> {
    let spells = prepared["player"]["spells"].as_array().unwrap();
    effect["chances"]
        .as_array()
        .unwrap()
        .iter()
        .map(|chance| {
            let spell = &spells[chance["spell"].as_u64().unwrap() as usize];
            let name = spell["class_spell"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| spell["action_id"].to_string());
            (name, chance["chance"].as_f64().unwrap())
        })
        .collect()
}

/// The sword's proc is a buff on the wearer, rolled at 1.95 a minute of its 3.4 s speed on its
/// white swings and Seal of Righteousness hits, and on none of the Paladin's spells.
#[test]
fn hexcalibur_rolls_its_measured_rate_on_melee_and_seal_hits() {
    let prepared = prepared_with(&request(20), Rules::Forever);
    let effect = proc_effect(&prepared, "Hexcalibur");
    assert_eq!(effect["kind"], "stat_proc");
    assert_eq!(effect["aura"], "Hexcalibur Proc");
    let rolled = rolled_on(&prepared, effect);
    for (spell, chance) in &rolled {
        assert!(
            (chance - PPM * SPEED / 60.0).abs() < 1e-9,
            "{spell} rolls {chance}"
        );
    }
    let names: Vec<&str> = rolled.iter().map(|(name, _)| name.as_str()).collect();
    assert!(
        names.iter().any(|name| name.contains("OtherActionAttack")),
        "{names:?}"
    );
    assert!(names.contains(&"seal_of_righteousness_proc"), "{names:?}");
    for spell in [
        "consecration",
        "exorcism",
        "holy_wrath",
        "holy_shock",
        "hammer_of_wrath",
        "judgement_of_righteousness",
    ] {
        assert!(
            !names.contains(&spell),
            "{spell} rolls the sword: {names:?}"
        );
    }
}

/// Every chance on hit weapon hears a seal's hit, at the main hand's chance.
#[test]
fn other_weapons_hear_seal_of_righteousness_too() {
    let prepared = prepared_with(&wielding(ROTCLEAVER_AXE), Rules::Forever);
    let effect = proc_effect(&prepared, "Wyr'raendor, the Rotcleaver");
    let rolled = rolled_on(&prepared, effect);
    let swing = rolled
        .iter()
        .find(|(name, _)| name.contains("OtherActionAttack"))
        .expect("the axe rolls on swings");
    let seal = rolled
        .iter()
        .find(|(name, _)| name == "seal_of_righteousness_proc")
        .unwrap_or_else(|| panic!("{rolled:?}"));
    assert!((seal.1 - swing.1).abs() < 1e-12, "{rolled:?}");
}

/// The buff holds 50 spell damage and 50 healing and changes nothing else.
#[test]
fn hexcalibur_grants_fifty_spell_damage_and_healing() {
    let prepared = prepared_with(&request(20), Rules::Forever);
    let combos = prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| {
            effect["kind"] == "stat_auras"
                && effect["auras"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|aura| aura == "Hexcalibur Proc")
        })
        .expect("the buff is a stat aura")["combos"]
        .as_array()
        .unwrap();
    // Some pair of combinations differs by the buff alone.
    let differs_by_buff = combos.iter().any(|low| {
        combos.iter().any(|high| {
            let low = low.as_object().unwrap();
            let high = high.as_object().unwrap();
            let delta = |stat: &str| {
                high.get(stat).and_then(Value::as_f64).unwrap_or(0.0)
                    - low.get(stat).and_then(Value::as_f64).unwrap_or(0.0)
            };
            let others_equal = low
                .keys()
                .chain(high.keys())
                .filter(|stat| *stat != "SpellDamage" && *stat != "HealingPower")
                .all(|stat| delta(stat).abs() < 1e-9);
            (delta("SpellDamage") - 50.0).abs() < 1e-9
                && (delta("HealingPower") - 50.0).abs() < 1e-9
                && others_equal
        })
    });
    assert!(differs_by_buff, "{combos:?}");
}

/// In a fight the buff procs about twice a minute or more (every white swing and seal hit rolls)
/// and, as procs refresh it rather than stack, it is up no longer than 10 sec a proc.
#[test]
fn hexcalibur_procs_in_a_fight() {
    let request = request(200);
    let seconds = request["encounter"]["duration"].as_f64().unwrap();
    let player = simulate(&prepared_with(&request, Rules::Forever));
    let aura = player["auras"]
        .as_array()
        .unwrap()
        .iter()
        .find(|aura| aura["id"]["spellId"] == HEXCALIBUR_BUFF)
        .expect("the buff is applied");
    let procs = aura["procsAvg"].as_f64().unwrap();
    let uptime = aura["uptimeSecondsAvg"].as_f64().unwrap();
    let per_minute = procs * 60.0 / seconds;
    assert!(
        (2.0..=8.0).contains(&per_minute),
        "{per_minute} procs a minute"
    );
    assert!(uptime > 0.3 * seconds && uptime <= procs * 10.0 + 1e-6);
}

/// The Go reference's rules leave the sword's proc unregistered, where they take the sword at all.
#[test]
fn the_reference_rules_do_not_proc_it() {
    let Ok(prepared) = prepare_json_with(
        request(3).to_string().as_bytes(),
        "rust",
        Rules::GoReference,
    ) else {
        return;
    };
    assert!(!prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .any(|effect| effect["trigger_aura"] == "Hexcalibur"));
}
