//! A warrior's own Sunder Armor under Forever's rules (5 December 2026). A Protection Warrior
//! reported on Discord that the sim never cast Sunder Armor with the raid's Expose Armor or the
//! raid's Sunder Armor set: the cast waited for the target's armor category, which either holds
//! for the whole fight. Public Forever combat logs (28 dungeon reports with both debuffs) show
//! warriors casting Sunder Armor 73 times on targets under Expose Armor, each cast going through
//! (hits, misses, dodges and parries logged) and none applying the debuff; a cast on a debuff at
//! 5 stacks refreshes it (1,812 refreshes). Iceblade Hacker's Frost hit followed 80.6% of landed
//! Sunder Armor casts in the same logs, until Blizzard's hotfixes of 8 December 2026 took the
//! non-damaging attacks off it.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json, simulate_prepared,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const REQUEST: &str = "fixtures/forever-gaps/protection-warrior-sunder-20261205.request.json";
const SUNDER: i64 = 11597;
const ICEBLADE_HIT: i64 = 1298414;

fn request(sunder: bool, expose: bool, iterations: i64) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REQUEST);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(iterations);
    let debuffs = request["raid"]["debuffs"].as_object_mut().unwrap();
    debuffs.insert("sunderArmor".into(), json!(sunder));
    debuffs.insert("exposeArmor".into(), json!(expose));
    request
}

fn player(request: &mut Value) -> &mut Value {
    &mut request["raid"]["parties"][0]["players"][0]
}

/// A rotation of Sunder Armor alone, only while the target's Sunder Armor is under 5 stacks
/// when `below_five`.
fn sunder_only(request: &mut Value, below_five: bool) {
    let mut line = json!({"action": {"castSpell": {"spellId": {"spellId": SUNDER, "rank": 5}}}});
    if below_five {
        line["action"]["condition"] = json!({"cmp": {
            "lhs": {"auraNumStacks": {"auraId": {"spellId": SUNDER, "rank": 5},
                "sourceUnit": {"type": "CurrentTarget"}}},
            "op": "OpLt", "rhs": {"const": {"val": "5"}}}});
    }
    player(request)["rotation"] = json!({"type": "TypeAPL", "priorityList": [line]});
}

fn simulate(request: &Value) -> Value {
    let prepared = prepare_json(request.to_string().as_bytes(), "rust").unwrap();
    let prepared: PreparedV2 = serde_json::from_value(prepared).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    simulate_prepared(&prepared).unwrap().result
}

fn action<'a>(result: &'a Value, id: &Value) -> Option<&'a Value> {
    result["raidMetrics"]["parties"][0]["players"][0]["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|action| &action["id"] == id)
}

fn total(action: Option<&Value>, field: &str) -> f64 {
    action.map_or(0.0, |action| {
        action["targets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|target| target[field].as_f64().unwrap_or(0.0))
            .sum()
    })
}

/// Casts that landed: neither missed, dodged nor parried.
fn landed(action: Option<&Value>) -> f64 {
    total(action, "casts")
        - total(action, "misses")
        - total(action, "dodges")
        - total(action, "parries")
}

fn sunder_casts(result: &Value) -> f64 {
    total(action(result, &json!({"spellId": SUNDER})), "casts")
}

/// The uptime of the target's aura of that id.
fn target_uptime(result: &Value, id: &Value) -> f64 {
    result["encounterMetrics"]["targets"][0]["auras"]
        .as_array()
        .unwrap()
        .iter()
        .find(|aura| &aura["id"] == id)
        .and_then(|aura| aura["uptimeSecondsAvg"].as_f64())
        .unwrap_or(0.0)
}

#[test]
fn sunder_armor_is_cast_under_the_raids_expose_armor_without_applying() {
    for sunder in [false, true] {
        let mut request = request(sunder, true, 200);
        sunder_only(&mut request, false);
        let result = simulate(&request);
        let iterations = result["iterationsDone"].as_f64().unwrap();
        assert!(
            sunder_casts(&result) / iterations > 50.0,
            "raid Sunder Armor {sunder}: {} casts a fight",
            sunder_casts(&result) / iterations
        );
        // Expose Armor keeps the warrior's debuff off the target.
        assert_eq!(target_uptime(&result, &json!({"spellId": SUNDER})), 0.0);
    }
}

#[test]
fn the_rotation_reads_the_raids_sunder_armor_as_the_warriors() {
    // Under 5 stacks only: the raid's ramp reaches 5 in five global cooldowns, after which the
    // warrior's line waits, as a debuff at 5 stacks reads 5 in the game.
    let mut raid = request(true, false, 200);
    sunder_only(&mut raid, true);
    let result = simulate(&raid);
    let casts = sunder_casts(&result) / result["iterationsDone"].as_f64().unwrap();
    assert!(casts > 0.0 && casts <= 5.0, "{casts} casts a fight");
    // The warrior's casts stack and refresh the raid's debuff, never a second one.
    assert_eq!(target_uptime(&result, &json!({"spellId": SUNDER})), 0.0);
    assert!(target_uptime(&result, &json!({"spellId": SUNDER, "tag": -1})) > 100.0);

    // Under Expose Armor no Sunder Armor is on the target, so the line casts throughout.
    let mut expose = request(false, true, 200);
    sunder_only(&mut expose, true);
    let result = simulate(&expose);
    let casts = sunder_casts(&result) / result["iterationsDone"].as_f64().unwrap();
    assert!(casts > 50.0, "{casts} casts a fight");
}

#[test]
fn without_the_raids_armor_debuffs_the_warrior_stacks_its_own() {
    let mut request = request(false, false, 200);
    sunder_only(&mut request, true);
    let result = simulate(&request);
    let casts = sunder_casts(&result) / result["iterationsDone"].as_f64().unwrap();
    // The line casts until the warrior's own debuff holds 5 stacks, and again as it runs out.
    assert!((5.0..30.0).contains(&casts), "{casts} casts a fight");
    assert!(target_uptime(&result, &json!({"spellId": SUNDER})) > 100.0);
}

#[test]
fn iceblade_hacker_skips_a_landed_sunder_armor() {
    let mut request = request(true, true, 200);
    sunder_only(&mut request, false);
    request["raid"]["parties"][0]["buffs"]
        .as_object_mut()
        .unwrap()
        .remove("windfuryTotem");
    // Iceblade Hacker in the main hand, in place of Felstriker.
    player(&mut request)["equipment"]["items"][14] = json!({"id": 13952});
    let result = simulate(&request);
    let autos = landed(action(
        &result,
        &json!({"otherId": "OtherActionAttack", "tag": 1}),
    ));
    let sunders = landed(action(&result, &json!({"spellId": SUNDER})));
    let frost_hit = action(&result, &json!({"spellId": ICEBLADE_HIT}));
    let frost = total(frost_hit, "hits") + total(frost_hit, "crits");
    assert!(sunders > 0.0);
    // A chance of 1 on every landed main hand hit that deals damage: since the hotfixes of 8
    // December 2026 Sunder Armor, which deals none, rolls nothing.
    assert_eq!(frost, autos, "{autos} autos and {sunders} Sunder Armor");
}
