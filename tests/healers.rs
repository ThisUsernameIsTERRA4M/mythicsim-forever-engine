//! MythicSim's healer sims for the Priest, the Restoration Druid and the Restoration Shaman,
//! which Rust alone runs: the Go engine has none of their heals, so there is no Go golden (the
//! Holy Paladin has Go goldens, in the fixture family). Each request in `fixtures/healers`
//! prepares in Rust, passes the gate and heals.
//!
//! Under Forever's rules a healer sim counts only the share of each heal real healers do not
//! overheal (`prepare::overheal`), so each heal line logs what heals and the overhealing beside
//! it; their sum is the heal the client rows give. A heal over time's tick rolls the healing crit
//! there too, as its row states Periodic Can Crit.
//!
//! Two kinds of check:
//!
//! - The first fight's log lines below pin one heal of each kind to the amount its client rows
//!   give, worked out by hand in the comments: the rank's amount at level 60, its coefficient on
//!   the healing power the line states, and the talents' client modifiers at their ranks.
//! - `<name>.rust-golden.json` keeps the whole fight's healing by spell, as Rust made it, so a
//!   change that moves it shows. It is not evidence that the numbers are right; the log lines
//!   are. Regenerate it with `UPDATE_HEALER_GOLDENS=1 cargo test --test healers` after a change
//!   that should move it, and say why in the commit.

#[path = "support/live_items.rs"]
mod live_items;

#[path = "classes/shaman/prepare/healing_ranks.rs"]
mod shaman_healing_ranks;

#[path = "classes/druid/restoration/wild_growth.rs"]
mod wild_growth;

#[path = "classes/druid/restoration/insight.rs"]
mod insight;

#[path = "classes/priest/holy/onyxia_mending.rs"]
mod onyxia_mending;

#[path = "classes/priest/prepare/healing_ranks.rs"]
mod healing_ranks;

use forever_engine::{check_prepared, prepare, prepare_json_with, simulate_prepared, Rules};
use serde_json::{json, Map, Value};
use std::{fs, path::Path};

fn fixtures() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/healers"))
}

/// A healer request as Forever's rules read it: the Restoration druid's talents in hotfix push
/// 113531's order (Reflection and Subtlety swap, Bloom takes Gift of the Earthmother's square).
fn forever_request(name: &str) -> Vec<u8> {
    let request = fs::read(fixtures().join(format!("{name}.request.json"))).unwrap();
    if name != "restoration-druid" {
        return request;
    }
    let mut value: Value = serde_json::from_slice(&request).unwrap();
    value["raid"]["parties"][0]["players"][0]["talentsString"] =
        json!("05002001--5053005153113051");
    serde_json::to_vec(&value).unwrap()
}

/// The fight's result for a healer request: prepared in Rust, gated and simulated.
fn run(name: &str) -> Value {
    let request = forever_request(name);
    let prepared = prepare(&request, "rust").unwrap_or_else(|err| panic!("{name}: {err:?}"));
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{name}: {err:?}"));
    simulate_prepared(&prepared)
        .unwrap_or_else(|err| panic!("{name}: {err:?}"))
        .result
}

/// [`run`] under the Go reference's rules, where no heal follows the party's damage.
fn run_reference(name: &str) -> Value {
    let request = fs::read(fixtures().join(format!("{name}.request.json"))).unwrap();
    let value = prepare_json_with(&request, "rust", Rules::GoReference)
        .unwrap_or_else(|err| panic!("{name}: {err:?}"));
    assert!(
        !value.to_string().contains("\"party\""),
        "{name}: the reference has no party damage"
    );
    let prepared = serde_json::from_value(value).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{name}: {err:?}"));
    simulate_prepared(&prepared)
        .unwrap_or_else(|err| panic!("{name}: {err:?}"))
        .result
}

/// A heal's players reached a cast: its hits and crits over its casts.
fn players_a_cast(result: &Value, spell: i64) -> f64 {
    let action = player(result)["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|action| action["id"]["spellId"] == spell)
        .unwrap();
    let sum = |key: &str| -> f64 {
        action["targets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|target| target[key].as_f64().unwrap_or(0.0))
            .sum()
    };
    (sum("hits") + sum("crits")) / sum("casts")
}

fn player(result: &Value) -> &Value {
    &result["raidMetrics"]["parties"][0]["players"][0]
}

/// The player's healing per second and, by action, what each did in every fight together.
fn summary(result: &Value) -> Value {
    let player = player(result);
    let mut actions = Map::new();
    for action in player["actions"].as_array().unwrap() {
        let sum = |key: &str| -> f64 {
            action["targets"]
                .as_array()
                .unwrap()
                .iter()
                .map(|target| target[key].as_f64().unwrap_or(0.0))
                .sum()
        };
        let healing = sum("healing") + sum("shielding");
        if healing == 0.0 {
            continue;
        }
        actions.insert(
            action["id"].to_string(),
            json!({
                "casts": sum("casts"), "hits": sum("hits"), "crits": sum("crits"),
                "ticks": sum("ticks"), "crit_ticks": sum("critTicks"),
                "healing": sum("healing"), "shielding": sum("shielding"),
                "overhealing": sum("overhealing"),
            }),
        );
    }
    json!({"hps": player["hps"]["avg"], "seconds_oom": player["secondsOomAvg"], "actions": actions})
}

/// The summary equals its golden, or the golden is rewritten when asked.
fn golden(name: &str, result: &Value) {
    let path = fixtures().join(format!("{name}.rust-golden.json"));
    let actual = summary(result);
    if std::env::var_os("UPDATE_HEALER_GOLDENS").is_some() {
        fs::write(&path, serde_json::to_string_pretty(&actual).unwrap() + "\n").unwrap();
        return;
    }
    let expected: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        actual, expected,
        "{name}: the healing moved from its golden"
    );
}

/// The first fight's log has every one of these lines.
fn logs(name: &str, result: &Value, lines: &[&str]) {
    let log = result["logs"].as_str().unwrap();
    for line in lines {
        assert!(
            log.contains(line),
            "{name}: the first fight never logs {line:?}"
        );
    }
}

/// The 38/13 Holy priest: Spiritual Healing 3 (10% direct and periodic), Improved Renew 3
/// (15%), Twin Disciplines 5 (5% periodic on Renew), Improved Power Word: Shield 3 (20%), on
/// 259 healing power (since the 11 November live rows of Spellweaver's Turban, Amplifying
/// Cloak, Maleki's Footwraps and the rest of its gear, and the 17 November live row of Scepter of
/// Interminable Focus, whose Forever tooltip states no healing).
#[test]
fn holy_priest_heals_as_its_rows_state() {
    let result = run("holy-priest");
    logs(
        "holy-priest",
        &result,
        &[
            // Prayer of Mending rank 1 (401859): 172 + 0.429 x 259 = 283.111, then +10%, on
            // each charge that heals.
            "{SpellID: 401859} [DEBUG] HealingPower: 259.0, BaseHealing:283.1, AfterCasterMods:311.4",
            // Power Word: Shield rank 10 (10901): 928 + 0.1 x 259 = 953.9, then +20%.
            "{SpellID: 10901} Shield for 1144.680.",
            // Renew rank 9 (10929; rank 10, 25315, is an Ahn'Qiraj 20 book rank that Forever's
            // rules leave out): 134 + 0.2 x 259 = 185.8 a tick, then 1.10 x 1.15 x 1.05,
            // 246.789, of which Renew's 16.06% is overhealing.
            "{SpellID: 10929} tick Hit for 207.155 healing, 39.634 overhealing.",
        ],
    );
    // Under Forever's rules a charge heals only when the player holding it is hit
    // (`prepare::party_damage`): the tank about once a second, the others about once every five
    // seconds. Recast every ten seconds or so, a cast heals about three charges before the next
    // replaces it; the same process drawn a million times in Python gives 2.97 at ten seconds
    // and 3.03 at 10.3.
    let charges = players_a_cast(&result, 401859);
    assert!(
        (2.85..=3.2).contains(&charges),
        "{charges} Prayer of Mending charges a cast"
    );
    // The Go reference's rules heal all five charges at once.
    let reference = run_reference("holy-priest");
    assert_eq!(players_a_cast(&reference, 401859), 5.0);
    golden("holy-priest", &result);
}

/// The 46-point Restoration druid: Gift of Nature 5 (10% direct and periodic), Improved
/// Rejuvenation 3 (15%), Genesis 5 (10% periodic since hotfix push 113531, which also gives Wild
/// Growth a cast), Nature's Splendor, on 335 healing power (since the 11 November live rows of
/// Spellweaver's Turban, Amplifying Cloak, Hands of Power and the rest of its gear, and the 17
/// November live row of Scepter of Interminable Focus).
#[test]
fn restoration_druid_heals_as_its_rows_state() {
    let result = run("restoration-druid");
    logs(
        "restoration-druid",
        &result,
        &[
            // Wild Growth rank 3 (1238215), middle tick: 97 + 0.066 x 335 = 119.11 (0.066 since hotfix
            // push 113718, tests/hotfix_113718.rs), then 1.10 x 1.10 (Gift of Nature, and Genesis
            // 5/5 at 2% a rank, whose first effect names Wild Growth), on each of five players,
            // 144.123, of which a group heal's 24.58% is overhealing.
            "{SpellID: 1238215} tick Hit for 108.698 healing, 35.425 overhealing.",
            // Rejuvenation rank 10 (9841; rank 11, 25299, is an Ahn'Qiraj 20 book rank that
            // Forever's rules leave out): 161 + 0.2 x 335 = 228 a tick, then 1.10 x 1.15 x 1.10
            // (Genesis 5/5 at 2% a rank since hotfix push 113531), 317.262, of which
            // Rejuvenation's 17.76% is overhealing.
            "{SpellID: 9841} tick Hit for 260.916 healing, 56.346 overhealing.",
            // Swiftmend uses that Rejuvenation's five ticks with Nature's Splendor, 1586.3,
            // including Gift of Nature and Genesis in the periodic snapshot.
            "{SpellID: 18562} [DEBUG] HealingPower: 335.0, BaseHealing:1586.3, AfterCasterMods:1586.3",
        ],
    );
    wild_growth::check_casts(&result, 1238215, 97.0, 2);
    golden("restoration-druid", &result);
}

/// Rejuvenation rank 1 ticks at its penalized coefficient; Swiftmend copies the full coefficient.
#[test]
fn swiftmend_copies_full_healing_power_from_a_downranked_hot() {
    let mut request = request_value("restoration-druid");
    rotation_of(&mut request)["priorityList"] = json!([
        {"action":{"castSpell":{"spellId":{"spellId":18562}}}},
        {"action":{"castSpell":{"spellId":{"spellId":774}}}}
    ]);
    let mut prepared = prepare_json_with(
        &serde_json::to_vec(&request).unwrap(),
        "rust",
        Rules::Forever,
    )
    .unwrap();
    let run = |value: &Value| {
        let input = serde_json::from_value(value.clone()).unwrap();
        check_prepared(&input).unwrap();
        simulate_prepared(&input).unwrap().result
    };
    let measured = run(&prepared);
    let heals = prepared["effects"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|effect| effect["kind"] == "heals")
        .unwrap()["heals"]
        .as_array_mut()
        .unwrap();
    let low = heals
        .iter_mut()
        .find(|heal| heal["spell_id"] == 774)
        .unwrap();
    let full = low
        .as_object_mut()
        .unwrap()
        .remove("copied_tick_coefficient")
        .unwrap();
    assert!(heals
        .iter()
        .find(|heal| heal["spell_id"] == 9841)
        .unwrap()
        .get("copied_tick_coefficient")
        .is_none());
    let without_copy = run(&prepared);
    let spell = prepared["player"]["spells"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|spell| spell["action_id"]["spell_id"] == 774)
        .unwrap();
    assert!(spell["dot"]["bonus_coefficient"].as_f64().unwrap() < full.as_f64().unwrap());
    spell["dot"]["bonus_coefficient"] = full;
    let full_ticks = run(&prepared);
    let swift = |result: &Value| base_healing(result, 18562);
    let tick = |result: &Value| action_total(result, 774, "healing");
    assert!(!swift(&measured).is_empty());
    assert_eq!(swift(&measured), swift(&full_ticks));
    assert!(swift(&measured)[0] > swift(&without_copy)[0]);
    assert_eq!(tick(&measured), tick(&without_copy));
    assert!(tick(&full_ticks) > tick(&measured) && tick(&measured) > 0.0);
}

/// Bloom's triggered heal uses Spirit and can critically heal for 150%.
#[test]
fn bloom_heals_the_druids_spirit_when_a_heal_over_time_ends() {
    let mut without = request_value("restoration-druid");
    without["raid"]["parties"][0]["players"][0]["talentsString"] =
        json!("05002001--5053005053113051");
    assert_eq!(action_total(&run_value(&without), 1328622, "healing"), 0.0);
    let with = run("restoration-druid");
    let hits = action_total(&with, 1328622, "hits");
    let crits = action_total(&with, 1328622, "crits");
    assert!(hits > 0.0 && crits > 0.0);
    let healing = action_total(&with, 1328622, "healing");
    let overhealing = action_total(&with, 1328622, "overhealing");
    let spirit = 306.0; // The equipped and buffed fixture's Spirit.
    assert!((healing + overhealing - (hits + 1.5 * crits) * spirit).abs() < 1e-6);
    assert!((overhealing / (healing + overhealing) - 0.0537).abs() < 1e-9);
}

#[test]
fn onyxia_flash_of_light_uses_the_landing_time() {
    // Both casts start before the cutoff. Only the first lands in the opening.
    for (start, time, share) in [("118s", "[119.50]", 0.5912), ("118.5s", "[120.00]", 0.2773)] {
        let mut request = request_value("holy-paladin");
        request["simOptions"]["iterations"] = json!(1);
        request["encounter"]["duration"] = json!(120.5);
        request["encounter"]["durationVariation"] = json!(0);
        request["encounter"]["targets"][0]["id"] = json!(10184);
        rotation_of(&mut request)["priorityList"] = json!([
            {"action":{"wait":{"duration":{"const":{"val":start}}},
                "condition":{"cmp":{"lhs":{"currentTime":{}},"op":"OpLt","rhs":{"const":{"val":start}}}}}},
            {"action":{"castSpell":{"spellId":{"spellId":19943},"target":{"type":"Self"}}}}
        ]);
        let result = run_value(&request);
        assert!(result["logs"].as_str().unwrap().lines().any(|line| {
            line.starts_with(time) && line.contains("Completed cast {SpellID: 19943}")
        }));
        let overheal = action_total(&result, 19943, "overhealing");
        let gross = overheal + action_total(&result, 19943, "healing");
        assert!(
            (overheal / gross - share).abs() < 1e-9,
            "{time} {overheal} / {gross}"
        );
    }
}

#[test]
fn onyxia_swiftmend_uses_the_time_of_the_direct_heal() {
    // Both Rejuvenations start in the opening. The second Swiftmend lands at 120s.
    for (start, time, share) in [("117s", "[118.50]", 0.81), ("118.5s", "[120.00]", 0.89)] {
        let mut request = request_value("restoration-druid");
        request["simOptions"]["iterations"] = json!(1);
        request["encounter"]["duration"] = json!(121);
        request["encounter"]["durationVariation"] = json!(0);
        request["encounter"]["targets"][0]["id"] = json!(10184);
        request["encounter"]["onyxiaRaidSize"] = json!(39);
        request["encounter"]["onyxiaHealers"] = json!(10);
        rotation_of(&mut request)["priorityList"] = json!([
            {"action":{"wait":{"duration":{"const":{"val":start}}},
                "condition":{"cmp":{"lhs":{"currentTime":{}},"op":"OpLt","rhs":{"const":{"val":start}}}}}},
            {"action":{"castSpell":{"spellId":{"spellId":18562},"target":{"type":"Self"}}}},
            {"action":{"castSpell":{"spellId":{"spellId":9841},"target":{"type":"Self"}}}}
        ]);
        let result = run_value(&request);
        assert_eq!(action_total(&result, 18562, "casts"), 1.0);
        let log = result["logs"].as_str().unwrap();
        assert!(
            log.lines()
                .any(|line| line.starts_with(time)
                    && line.contains("Completed cast {SpellID: 18562}"))
        );
        let net = action_total(&result, 18562, "healing");
        let gross = net + action_total(&result, 18562, "overhealing");
        assert!(gross > 0.0 && (net / gross - share).abs() < 1e-9);
    }
}

#[test]
fn swiftmend_keeps_both_periodic_heals_and_their_natural_bloom() {
    for (hot, expected_ticks) in [(9841, 5.0), (9858, 9.0)] {
        let mut request = request_value("restoration-druid");
        request["simOptions"]["iterations"] = json!(1);
        request["encounter"]["duration"] = json!(31);
        request["encounter"]["durationVariation"] = json!(0);
        rotation_of(&mut request)["priorityList"] = json!([
            {"action":{"castSpell":{"spellId":{"spellId":hot},"target":{"type":"Self"}},
                "condition":{"cmp":{"lhs":{"currentTime":{}},"op":"OpLt","rhs":{"const":{"val":"1s"}}}}}},
            {"action":{"castSpell":{"spellId":{"spellId":18562},"target":{"type":"Self"}},
                "condition":{"cmp":{"lhs":{"currentTime":{}},"op":"OpLt","rhs":{"const":{"val":"10s"}}}}}},
            {"action":{"wait":{"duration":{"const":{"val":"250ms"}}}}}
        ]);
        let result = run_value(&request);
        assert_eq!(action_total(&result, hot, "casts"), 1.0);
        assert_eq!(action_total(&result, 18562, "casts"), 1.0);
        let ticks = action_total(&result, hot, "ticks") + action_total(&result, hot, "critTicks");
        assert_eq!(ticks, expected_ticks, "periodic heal {hot}");
        // Swiftmend copies the full periodic heal, including its healing talents once.
        let gross_tick = player(&result)["actions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|action| action["id"]["spellId"] == hot)
            .unwrap()["targets"]
            .as_array()
            .unwrap()
            .iter()
            .find_map(|target| {
                let ticks = &target["noncritHealingTicks"];
                Some(ticks["total"].as_f64()? / ticks["count"].as_f64()?)
            })
            .unwrap();
        let swiftmend =
            action_total(&result, 18562, "healing") + action_total(&result, 18562, "overhealing");
        let crit = action_total(&result, 18562, "crits");
        assert!((swiftmend - gross_tick * expected_ticks * (1.0 + 0.5 * crit)).abs() < 1e-6);
        let blooms =
            action_total(&result, 1328622, "hits") + action_total(&result, 1328622, "crits");
        assert_eq!(blooms, 1.0, "periodic heal {hot}");
    }
}

/// Both periodic heals can be active when Swiftmend lands. Either can provide the larger heal.
#[test]
fn swiftmend_uses_the_larger_periodic_heal() {
    fn amount(hots: &[i64]) -> f64 {
        let mut request = request_value("restoration-druid");
        request["simOptions"]["iterations"] = json!(1);
        request["encounter"]["duration"] = json!(14);
        request["encounter"]["durationVariation"] = json!(0);
        let mut actions = Vec::new();
        for id in hots.iter().copied().chain([18562]) {
            let spell = json!({"spellId": id});
            actions.push(json!({"action":{
                "castSpell":{"spellId":spell,"target":{"type":"Self"}},
                "condition":{"cmp":{"lhs":{"spellCpm":{"spellId":spell}},
                    "op":"OpLt","rhs":{"const":{"val":"0.01"}}}}
            }}));
        }
        actions.push(json!({"action":{"wait":{"duration":{"const":{"val":"100ms"}}}}}));
        rotation_of(&mut request)["priorityList"] = Value::Array(actions);
        let result = run_value(&request);
        for id in hots.iter().copied().chain([18562]) {
            assert_eq!(action_total(&result, id, "casts"), 1.0);
        }
        base_healing(&result, 18562)[0]
    }

    for (rejuvenation, regrowth, expect_regrowth) in [(774, 9858, true), (9841, 8936, false)] {
        let rejuv = amount(&[rejuvenation]);
        let reg = amount(&[regrowth]);
        assert_eq!(reg > rejuv, expect_regrowth);
        assert_eq!(amount(&[rejuvenation, regrowth]), rejuv.max(reg));
    }
}

/// Each recipient gets five three-second ticks and one Bloom at expiration, up to fight end.
/// Test the full timeline including an old tick due exactly when the next cast lands.
#[test]
fn bloom_follows_every_heal_over_time_to_its_end() {
    let mut request = request_value("restoration-druid");
    request["simOptions"]["iterations"] = json!(1);
    request["encounter"]["duration"] = json!(22.45);
    request["encounter"]["durationVariation"] = json!(0);
    rotation_of(&mut request)["priorityList"] = json!([{"action":{"castSpell":{
        "spellId":{"spellId":9841},"target":{"type":"Self"}}}}]);
    let result = run_value(&request);
    let log = result["logs"].as_str().unwrap();
    let times = |fragment: &str| -> Vec<i32> {
        log.lines()
            .filter(|line| line.contains(fragment))
            .map(|line| {
                let at: f64 = line[1..line.find(']').unwrap()].parse().unwrap();
                (100.0 * at).round() as i32
            })
            .collect()
    };
    let casts = times("Completed cast {SpellID: 9841}");
    assert!(casts.len() > 8);
    let expected = |offsets: &[i32]| {
        let mut events = Vec::new();
        for cast in &casts {
            for offset in offsets {
                let at = cast + offset;
                if at <= 2245 {
                    events.push(at);
                }
            }
        }
        events.sort_unstable();
        events
    };
    assert_eq!(
        times("{SpellID: 9841} tick "),
        expected(&[300, 600, 900, 1200, 1500])
    );
    let mut blooms = times("{SpellID: 1328622} Hit for");
    blooms.extend(times("{SpellID: 1328622} Crit for"));
    blooms.sort_unstable();
    assert_eq!(blooms, expected(&[1500]));
}

/// The 40-point Restoration shaman: Purification 5 (10% direct and periodic), Healing Way 3
/// (25% on Healing Wave), Restorative Totems 5 (25% on Healing Stream's ticks).
#[test]
fn restoration_shaman_heals_as_its_rows_state() {
    let result = run("restoration-shaman");
    let log = result["logs"].as_str().unwrap();
    // Chain Heal rank 3 (10623) lands on up to three players, each with its own roll of 473 to
    // 539 plus 0.714 of healing power, the second at half and the third at a quarter. The heals
    // of one cast land on one timestamp.
    // Riptide boosts all three rolls on the same cast. Infer the multiplier from the
    // first player alone so a missing or double bonus on a jump fails the range check.
    let field = |line: &str, name: &str| -> f64 {
        let at = line.find(name).unwrap() + name.len();
        line[at..].split(',').next().unwrap().parse().unwrap()
    };
    let mut casts: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut last_at = String::new();
    for line in log
        .lines()
        .filter(|line| line.contains("{SpellID: 10623} [DEBUG]"))
    {
        let heal = (field(line, "HealingPower: "), field(line, "BaseHealing:"));
        // The heals of one cast land together, on one timestamp.
        let at = line[..line.find(']').unwrap()].to_string();
        match casts.last_mut() {
            Some(cast) if at == last_at => cast.push(heal),
            _ => casts.push(vec![heal]),
        }
        last_at = at;
    }
    assert!(!casts.is_empty());
    let mut boosted_triples = 0;
    for cast in &casts {
        assert!(cast.len() <= 3, "{} Chain Heal jumps", cast.len());
        let (power, first) = cast[0];
        let multiplier = if (472.5..=539.5).contains(&(first - 0.714 * power)) {
            1.0
        } else {
            if cast.len() == 3 {
                boosted_triples += 1;
            }
            1.50
        };
        for (jump, &(healing_power, base)) in cast.iter().enumerate() {
            let roll = base / multiplier / 0.5f64.powi(jump as i32) - 0.714 * healing_power;
            assert!((472.5..=539.5).contains(&roll), "jump {jump}: roll {roll}");
        }
    }
    assert!(boosted_triples > 0);
    // Under Forever's rules it jumps only to players hit in the last four seconds
    // (`prepare::party_damage`): each of the other four with 1 - e^(-0.2 x 4) = 55%, so a cast
    // reaches 2.72 players on average. The Go reference's rules reach all three.
    let players = players_a_cast(&result, 10623);
    assert!(
        (2.65..=2.79).contains(&players),
        "{players} players a Chain Heal"
    );
    let reference = run_reference("restoration-shaman");
    assert_eq!(players_a_cast(&reference, 10623), 3.0);
    // Riptide recast every 8 seconds (its cooldown under Forever's rules) keeps its 15 second heal
    // over time on each player, with an extra tick at application.
    let riptide = player(&result)["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|action| action["id"]["spellId"] == 1239243)
        .unwrap();
    let sum = |key: &str| -> f64 {
        riptide["targets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t[key].as_f64().unwrap_or(0.0))
            .sum()
    };
    let ticks = sum("ticks") + sum("critTicks");
    assert!(
        ticks > 5.5 * sum("casts"),
        "{ticks} ticks for {} casts",
        sum("casts")
    );
    golden("restoration-shaman", &result);
}

/// Under Forever's rules a healer sim names the overhealing share of each of its heals, and only
/// what is left counts: the Holy Paladin's Flash of Light, Holy Light and Holy Shock heals lose
/// their measured shares, so its healing per second falls by each heal's share of its healing.
/// The Go reference's rules, which the Holy Paladin's Go goldens use, and a damage spec name none.
#[test]
fn forever_healer_sims_count_healing_less_overhealing() {
    let family = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/mage/prepared-v2"
    ));
    let request = |name: &str| fs::read(family.join(format!("{name}.request.json"))).unwrap();
    // Without racials: the 26 October racials are Forever's own, and this compares the
    // overhealing split alone.
    let mut holy: Value = serde_json::from_slice(&request("holy-paladin-healing")).unwrap();
    holy["raid"]["parties"][0]["players"][0]["disableRacials"] = true.into();
    // Nor the items whose live rows carry other stats under Forever's rules.
    live_items::take_off_live_items(&mut holy["raid"]["parties"][0]["players"][0]);
    // Judgement of Wisdom rolls on a missed hit under the reference's rules and not under
    // Forever's, which would part the rolls: the raid leaves it off.
    holy["raid"]["debuffs"]["judgementOfWisdom"] = false.into();
    // Windfury Totem's proc is a weapon strike under Forever's rules and an extra swing under
    // the reference's, which would part the rolls too: the party stands none.
    holy["raid"]["parties"][0]["buffs"]["windfuryTotem"] = false.into();
    // Talents that mean the same in the reference's tree and push 113554's, which Forever's
    // rules read, so both draw the same rolls: Divine Strength 5, Healing Light 3, Infusion of
    // Light 2, Illumination 5, Divine Favor and Holy Shock; Precision 3, Guardian's Favor 2,
    // Toughness 5 and Anticipation 3.
    holy["raid"]["parties"][0]["players"][0]["talentsString"] = "50300000025101-50323".into();
    // The reference keeps the Ahn'Qiraj 20 book rank the rotation names (Holy Light IX, 25292)
    // where Forever's rules cast the rank below (Holy Light VIII, 10329), so the reference casts
    // that rank here too: both draw the same rolls.
    let reference_request = serde_json::to_string(&holy)
        .unwrap()
        .replace("25292", "10329");
    let reference =
        prepare_json_with(reference_request.as_bytes(), "rust", Rules::GoReference).unwrap();
    holy["raid"]["parties"][0]["players"][0]["talentsString"] =
        "05300015002001-003200005003".into();
    let holy = serde_json::to_vec(&holy).unwrap();
    let forever = prepare_json_with(&holy, "rust", Rules::Forever).unwrap();
    assert_eq!(forever["player"]["talents"], reference["player"]["talents"]);
    let share = |spell: i64| {
        forever["player"]["overheal"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["spell_id"] == spell)
            .map(|entry| entry["fraction"].as_f64().unwrap())
    };
    // Flash of Light rank 6, Holy Light rank 8 (rank 9 is an Ahn'Qiraj 20 book rank) and the Go
    // reference's Holy Shock heal.
    assert_eq!(share(19943), Some(0.0699));
    assert_eq!(share(10329), Some(0.1024));
    assert_eq!(share(25903), Some(0.0658));
    // Holy Shock's damage is no heal.
    assert_eq!(share(1311606), None);
    assert!(reference["player"].get("overheal").is_none());
    let shadow = request("shadow-priest-holy-nova");
    let shadow = prepare_json_with(&shadow, "rust", Rules::Forever).unwrap();
    assert!(shadow["player"].get("overheal").is_none());

    // The heals draw the same rolls either way, so each heal's healing and overhealing add up
    // to what the reference heals, split at its share.
    let sim = |prepared: &Value| {
        let prepared = serde_json::from_value(prepared.clone()).unwrap();
        simulate_prepared(&prepared).unwrap().result
    };
    // Forever's Spirit regeneration differs from the reference's (5 December 2026), which would
    // part the casts once mana runs short: the reference regenerates as Forever does here.
    let mut reference = reference;
    for key in [
        "spirit_regen_per_second",
        "regen_per_second_casting",
        "regen_per_second_not_casting",
    ] {
        reference["player"]["mana"][key] = forever["player"]["mana"][key].clone();
    }
    // Match the December 15 refund and Infusion duration in this isolated comparison.
    // Otherwise mana and cast times diverge before we can compare overhealing.
    for trigger in reference["effects"].as_array_mut().unwrap() {
        if trigger["kind"] == "illumination" {
            assert_eq!(trigger["refund"], 0.50);
            trigger["refund"] = json!(0.70);
        }
    }
    for aura in reference["player"]["auras"].as_array_mut().unwrap() {
        if aura["action_id"]["spell_id"] == 437063 {
            aura["callbacks"]
                .as_array_mut()
                .unwrap()
                .retain(|cb| cb != "on_cast_complete");
        }
    }
    // Give the comparison the same base Holy Shock heals as Forever.
    let heals = |prepared: &Value| -> usize {
        prepared["effects"]
            .as_array()
            .unwrap()
            .iter()
            .position(|effect| effect["kind"] == "paladin_heals")
            .unwrap()
    };
    let (live, frozen) = (heals(&forever), heals(&reference));
    let live_ranks = forever["effects"][live]["ranks"].clone();
    for rank in reference["effects"][frozen]["ranks"]
        .as_array_mut()
        .unwrap()
    {
        if rank["heal"] == "holy_shock_heal" {
            let same = live_ranks
                .as_array()
                .unwrap()
                .iter()
                .find(|live| live["spell_id"] == rank["spell_id"])
                .unwrap();
            for key in ["min", "max", "average", "variance"] {
                rank[key] = same[key].clone();
            }
        }
    }
    let (forever, reference) = (sim(&forever), sim(&reference));
    let totals = |result: &Value, spell: i64, key: &str| -> f64 {
        player(result)["actions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|action| action["id"]["spellId"] == spell)
            .flat_map(|action| action["targets"].as_array().unwrap())
            .map(|target| target[key].as_f64().unwrap_or(0.0))
            .sum()
    };
    for (spell, fraction) in [(19943, 0.0699), (10329, 0.1024), (25903, 0.0658)] {
        let whole = totals(&reference, spell, "healing");
        let healing = totals(&forever, spell, "healing");
        let overhealing = totals(&forever, spell, "overhealing");
        assert!(whole > 0.0, "{spell} heals");
        assert!(
            ((healing + overhealing) / whole - 1.0).abs() < 1e-9,
            "{spell}"
        );
        assert!((overhealing / whole - fraction).abs() < 1e-9, "{spell}");
    }
    let hps = |result: &Value| player(result)["hps"]["avg"].as_f64().unwrap();
    assert!(hps(&forever) < hps(&reference));
}

/// Heal over time ticks crit in Forever: foreverlogs.gg's level 30 beta logs flag Renew,
/// Rejuvenation, Regrowth and Healing Stream Totem ticks as crits at 1.5 times the tick, mid-way
/// between normal ticks on the same player, at about the caster's direct heal crit share
/// (`validation/2026-10-25-heal-tick-crits.json`), and their client rows state Periodic Can Crit.
/// Under Forever's rules each tick rolls the healing crit on spell crit; the Go reference's
/// ticks never crit.
#[test]
fn forever_heal_ticks_crit_as_their_rows_state() {
    let request = fs::read(fixtures().join("restoration-druid.request.json")).unwrap();
    let forever = prepare_json_with(
        &forever_request("restoration-druid"),
        "rust",
        Rules::Forever,
    )
    .unwrap();
    let reference = prepare_json_with(&request, "rust", Rules::GoReference).unwrap();
    let flagged = |prepared: &Value, spell: i64| -> bool {
        prepared["effects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|effect| effect["kind"] == "heals")
            .flat_map(|effect| effect["heals"].as_array().unwrap())
            .find(|heal| heal["spell_id"] == spell)
            .map(|heal| heal["tick_can_crit"] == true)
            .unwrap()
    };
    // Rejuvenation rank 10 (rank 11 is an Ahn'Qiraj 20 book rank), Regrowth rank 9 and Wild
    // Growth rank 3; Healing Touch (rank 10) has no tick.
    for spell in [9841, 9858, 1238215] {
        assert!(flagged(&forever, spell), "{spell} ticks crit under Forever");
        assert!(
            !flagged(&reference, spell),
            "{spell} ticks never crit in Go"
        );
    }
    assert!(!flagged(&forever, 9889));

    let sim = |prepared: &Value| {
        let prepared = serde_json::from_value(prepared.clone()).unwrap();
        simulate_prepared(&prepared).unwrap().result
    };
    let (forever, reference) = (sim(&forever), sim(&reference));
    let totals = |result: &Value, spell: i64, key: &str| -> f64 {
        player(result)["actions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|action| action["id"]["spellId"] == spell)
            .flat_map(|action| action["targets"].as_array().unwrap())
            .map(|target| target[key].as_f64().unwrap_or(0.0))
            .sum()
    };
    // The druid's spell crit, 15.86% and 25.86% while Elune's Light is up: Rejuvenation takes
    // no crit bonus of its own.
    let crits = totals(&forever, 9841, "critTicks");
    let share = crits / (crits + totals(&forever, 9841, "ticks"));
    assert!(
        (0.15..0.2586).contains(&share),
        "Rejuvenation crits {share}"
    );
    for spell in [9841, 9858, 1238215] {
        assert_eq!(totals(&reference, spell, "critTicks"), 0.0, "{spell}");
        assert!(totals(&forever, spell, "critTicks") > 0.0, "{spell}");
    }
    // A crit tick heals 1.5 times the 317.262 a tick of Rejuvenation rank 10 heals (above),
    // 475.893, of which Rejuvenation's 17.76% is overhealing.
    logs(
        "restoration-druid",
        &forever,
        &["{SpellID: 9841} tick Crit for 391.374 healing, 84.519 overhealing."],
    );
}

/// Regrowth can finish before the pull and leave its first tick due at exactly zero. Rejuvenation
/// follows on schedule. With no combat casts, only the two in-combat ticks count toward HPS.
#[test]
fn prepull_heals_keep_their_timing_and_only_combat_ticks_count() {
    let mut request = request_value("restoration-druid");
    request["encounter"]["duration"] = json!(1.1);
    request["encounter"]["durationVariation"] = json!(0);
    request["simOptions"]["iterations"] = json!(1);
    let rotation = rotation_of(&mut request);
    let precast = |id: i32, at: &str| {
        json!({
            "action": {"castSpell": {"spellId": {"spellId": id}, "target": {"type": "Self"}}},
            "doAtValue": {"const": {"val": at}}
        })
    };
    rotation["prepullActions"] = json!([precast(9858, "-5s"), precast(9841, "-2s")]);
    rotation["priorityList"] =
        json!([{"action": {"wait": {"duration": {"const": {"val": "250ms"}}}}}]);
    let result = run_value(&request);
    let log = result["logs"].as_str().unwrap();
    let mut logged = 0.0;
    let mut excess = 0.0;
    for (spell, completed, tick) in [(9858, "[-3.00]", "[0.00]"), (9841, "[-2.00]", "[1.00]")] {
        let id = format!("{{SpellID: {spell}}}");
        assert!(log
            .lines()
            .any(|line| line.starts_with(completed)
                && line.contains(&format!("Completed cast {id}"))));
        let line = log
            .lines()
            .find(|line| line.starts_with(tick) && line.contains(&format!("{id} tick ")))
            .unwrap();
        let amount = line
            .split_once(" for ")
            .unwrap()
            .1
            .split_once(" healing")
            .unwrap()
            .0
            .parse::<f64>()
            .unwrap();
        logged += amount;
        // The log rounds each amount to three decimal places.
        assert!((action_total(&result, spell, "healing") - amount).abs() < 0.001);
        let overheal = line
            .split_once("healing, ")
            .unwrap()
            .1
            .split_once(" overhealing")
            .unwrap()
            .0
            .parse::<f64>()
            .unwrap();
        excess += overheal;
        assert_eq!(
            action_total(&result, spell, "hits") + action_total(&result, spell, "crits"),
            0.0
        );
        assert_eq!(
            action_total(&result, spell, "ticks") + action_total(&result, spell, "critTicks"),
            1.0
        );
    }
    assert!(
        (action_total(&result, 9858, "overhealing") + action_total(&result, 9841, "overhealing")
            - excess)
            .abs()
            < 0.002
    );
    assert!((player(&result)["hps"]["avg"].as_f64().unwrap() * 1.1 - logged).abs() < 0.002);
    assert!((player(&result)["burstHps"]["avg"].as_f64().unwrap() * 10.0 - logged).abs() < 0.002);

    // A Healing Touch that finishes well before the pull still casts and heals in the log.
    // With no periodic component, it contributes zero healing to either combat rate.
    rotation_of(&mut request)["prepullActions"] = json!([precast(9889, "-8s")]);
    request["simOptions"]["saveAllValues"] = json!(true);
    let result = run_value(&request);
    assert!(result["logs"]
        .as_str()
        .unwrap()
        .lines()
        .any(|line| line.starts_with("[-")
            && line.contains("{SpellID: 9889}")
            && line.contains(" healing")));
    for metric in ["hps", "burstHps"] {
        assert_eq!(player(&result)[metric]["allValues"], json!([0.0]));
    }
}

/// A healer sim under Forever's rules reports its burst healing beside its healing per second:
/// the most it healed in any ten seconds of each fight, over ten seconds (`prepare::burst_hps`).
/// It is at least the fight's whole healing per second, and at most all of a fight's healing in
/// ten seconds. The Go reference's rules report none.
#[test]
fn forever_healer_sims_report_burst_healing() {
    for name in ["holy-priest", "restoration-druid", "restoration-shaman"] {
        let result = run(name);
        let player = player(&result);
        let hps = player["hps"]["avg"].as_f64().unwrap();
        let burst = player["burstHps"]["avg"].as_f64().unwrap();
        let fight = result["avgIterationDuration"].as_f64().unwrap_or(120.0);
        println!("{name}: {hps:.1} HPS, burst {burst:.1}, fight {fight:.1} s");
        assert!(burst > hps, "{name}: burst {burst} at most {hps}");
        assert!(
            burst < hps * fight / 10.0,
            "{name}: burst {burst} above the fight's healing"
        );
        assert!(
            run_reference(name)["raidMetrics"]["parties"][0]["players"][0]
                .get("burstHps")
                .is_none(),
            "{name}: the reference reports burst"
        );
    }
}

/// The first fight's burst equals the best ten seconds of the healing its log lines show: every
/// heal, tick and shield on the healer, less overhealing. The log's times are rounded to the
/// hundredth of a second, so the check brackets it between windows a hundredth shorter and longer.
#[test]
fn the_first_fights_burst_is_its_best_ten_seconds_of_logged_healing() {
    let mut request: Value =
        serde_json::from_slice(&fs::read(fixtures().join("holy-priest.request.json")).unwrap())
            .unwrap();
    request["simOptions"]["saveAllValues"] = json!(true);
    let prepared = prepare(request.to_string().as_bytes(), "rust").unwrap();
    check_prepared(&prepared).unwrap();
    let result = simulate_prepared(&prepared).unwrap().result;
    let first = player(&result)["burstHps"]["allValues"][0]
        .as_f64()
        .unwrap();
    let mut heals: Vec<(f64, f64)> = Vec::new();
    for line in result["logs"].as_str().unwrap().lines() {
        let labels: Vec<&str> = line.splitn(4, "] [").collect();
        if labels.len() < 3 {
            continue;
        }
        let (unit, target) = (labels[1], labels[2].split(']').next().unwrap());
        if unit != target {
            continue;
        }
        let amount = if let Some(at) = line.find(" for ").filter(|_| line.contains(" healing")) {
            line[at + 5..].split(' ').next().unwrap()
        } else if let Some(at) = line.find(" Shield for ") {
            line[at + 12..].trim_end_matches('.')
        } else {
            continue;
        };
        let time: f64 = line[1..line.find(']').unwrap()].parse().unwrap();
        heals.push((time, amount.parse().unwrap()));
    }
    assert!(heals.len() > 50, "{} heals logged", heals.len());
    let best = |window: f64| -> f64 {
        heals
            .iter()
            .map(|&(end, _)| {
                heals
                    .iter()
                    .filter(|&&(at, _)| at > end - window && at <= end)
                    .map(|&(_, amount)| amount)
                    .sum::<f64>()
            })
            .fold(0.0, f64::max)
            / 10.0
    };
    let (low, high) = (best(9.99), best(10.01));
    assert!(
        low - 0.01 <= first && first <= high + 0.01,
        "burst {first}, logged {low} to {high}"
    );
}

/// Inner Focus (14751) makes the healer's next heal free and then ends: its client row has one
/// proc charge, and its cost effect's class mask names every heal. A heal spends it; a
/// healer's Inner Focus that no heal spent made every later heal free until the fight ended.
#[test]
fn a_heal_spends_inner_focus() {
    let mut request: Value =
        serde_json::from_slice(&fs::read(fixtures().join("holy-priest.request.json")).unwrap())
            .unwrap();
    request["simOptions"]["iterations"] = json!(1);
    // A fixed 200 second fight, so heals follow the second Inner Focus (its cooldown is three
    // minutes): a random length can end the fight on the very cast, as the fight of the 11
    // November live rows did at 180.00.
    request["encounter"]["duration"] = json!(200);
    request["encounter"]["durationVariation"] = json!(0);
    let prepared = prepare(request.to_string().as_bytes(), "rust").unwrap();
    check_prepared(&prepared).unwrap();
    let result = simulate_prepared(&prepared).unwrap().result;
    let lines: Vec<&str> = result["logs"].as_str().unwrap().lines().collect();
    let gains: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.contains("Aura gained: {SpellID: 14751}"))
        .map(|(i, _)| i)
        .collect();
    assert!(
        gains.len() >= 2,
        "{} Inner Focus casts in a 3 minute fight",
        gains.len()
    );
    for &gained in &gains {
        let faded = lines[gained..]
            .iter()
            .position(|line| line.contains("Aura faded: {SpellID: 14751}"))
            .map(|offset| gained + offset)
            .expect("Inner Focus fades");
        let time = |line: &str| -> f64 { line[1..line.find(']').unwrap()].parse().unwrap() };
        // Whatever spent it, it ends at once rather than at the fight's end.
        assert!(
            time(lines[faded]) - time(lines[gained]) < 3.0,
            "Inner Focus up from {} to {}",
            lines[gained],
            lines[faded]
        );
    }
    // After the last one, heals cost mana again.
    let last = *gains.last().unwrap();
    assert!(
        lines[last..]
            .iter()
            .any(|line| line.contains("Spent") && line.contains("mana from")),
        "no heal paid for mana after the last Inner Focus"
    );
}

/// A request's result, prepared in Rust under Forever's rules, gated and simulated.
fn run_value(request: &Value) -> Value {
    let request = serde_json::to_vec(request).unwrap();
    let prepared = prepare(&request, "rust").unwrap();
    check_prepared(&prepared).unwrap();
    simulate_prepared(&prepared).unwrap().result
}

/// A healer fixture's request as JSON, for a test to change.
fn request_value(name: &str) -> Value {
    serde_json::from_slice(&forever_request(name)).unwrap()
}

fn rotation_of(request: &mut Value) -> &mut Value {
    &mut request["raid"]["parties"][0]["players"][0]["rotation"]
}

mod friendly {
    use super::*;

    fn request(name: &str, duration: f64, actions: Value) -> Value {
        let mut request = request_value(name);
        request["simOptions"]["iterations"] = json!(1);
        request["encounter"]["duration"] = json!(duration);
        request["encounter"]["durationVariation"] = json!(0);
        *rotation_of(&mut request) = json!({"type":"TypeAPL","priorityList":actions});
        request
    }

    fn maintain(id: i32, count: i32, refresh_ms: i32) -> Value {
        json!({"action":{"maintainBuff":{"spellId":{"spellId":id},"maxTargets":count,"refreshMs":refresh_ms}}})
    }

    #[test]
    fn sparse_upkeep_only_ticks_on_selected_players() {
        let mut rule = maintain(9841, 2, 0);
        rule["action"]["maintainBuff"]["players"] = json!([2, 39]);
        let result = run_value(&request("restoration-druid", 20.0, json!([rule])));
        let log = result["logs"].as_str().unwrap();
        for player in [2, 39] {
            let prefix = format!(
                "] [Friendly player {player}] Periodic heal applied: {{SpellID: 9841}} for "
            );
            let duration = log
                .lines()
                .find_map(|line| line.split_once(&prefix))
                .unwrap()
                .1
                .strip_suffix("ns")
                .unwrap()
                .parse::<i64>()
                .unwrap();
            assert!(duration > 0);
            assert!(log.contains(&format!(
                "[Friendly player {player}] {{SpellID: 9841}} tick"
            )));
        }
        assert!(!log.contains("[Friendly player 1]"));
    }

    #[test]
    fn rejects_invalid_recipient_lists() {
        for players in [json!([0, 1]), json!([2, 2]), json!([1, 40]), json!([1])] {
            let mut rule = maintain(9841, 2, 0);
            rule["action"]["maintainBuff"]["players"] = players;
            let input = request("restoration-druid", 5.0, json!([rule]));
            if let Ok(prepared) = prepare(&serde_json::to_vec(&input).unwrap(), "rust") {
                assert!(check_prepared(&prepared).is_err(), "{rule}");
            }
        }
    }

    #[test]
    fn direct_heals_rotate_over_the_selected_recipients() {
        let result = run_value(&request(
            "holy-paladin",
            14.0,
            json!([{"action":{
                "castFriendlySpell":{"spellId":{"spellId":19943},"players":[0,2,5]}
            }}]),
        ));
        let log = result["logs"].as_str().unwrap();
        for player in [2, 5] {
            assert!(
                log.contains(&format!("[Friendly player {player}]")),
                "{log}"
            );
        }
        assert!(!log.contains("[Friendly player 1]"));
    }

    #[test]
    fn two_players_keep_independent_ticks_and_bloom_on_natural_expiry() {
        let input = request("restoration-druid", 17.9, json!([maintain(9841, 2, 0)]));
        let result = run_value(&input);
        let log = result["logs"].as_str().unwrap();
        assert_eq!(action_total(&result, 9841, "casts"), 4.0, "{log}");
        for player in 1..=2 {
            let label = format!("[Friendly player {player}]");
            assert_eq!(
                log.matches(&format!("{label} {{SpellID: 9841}} tick"))
                    .count(),
                5,
                "{log}"
            );
            assert_eq!(
                log.matches(&format!("{label} {{SpellID: 1328622}}"))
                    .count(),
                1
            );
        }
        assert!(!log.contains("Friendly player 3"));
    }

    #[test]
    fn refresh_clips_only_the_matching_player_and_prevents_early_bloom() {
        let input = request("restoration-druid", 15.9, json!([maintain(9841, 2, 2000)]));
        let result = run_value(&input);
        let log = result["logs"].as_str().unwrap();
        assert_eq!(action_total(&result, 9841, "casts"), 4.0, "{log}");
        assert_eq!(log.matches("{SpellID: 9841} tick").count(), 8, "{log}");
        assert!(!log.contains("{SpellID: 1328622}"));
    }

    #[test]
    fn self_and_friendly_player_have_separate_timers_and_spare_casts() {
        let input = request(
            "holy-priest",
            9.0,
            json!([
                {"action":{"castFriendlySpell":{"spellId":{"spellId":10929},"target":{"type":"FriendlyPlayer"}},
                 "condition":{"cmp":{"op":"OpLt","lhs":{"currentTime":{}},"rhs":{"const":{"val":"1s"}}}}}},
                maintain(10929,1,0),
                {"action":{"castSpell":{"spellId":{"spellId":10929},"target":{"type":"Self"}},
                 "condition":{"cmp":{"op":"OpLt","lhs":{"currentTime":{}},"rhs":{"const":{"val":"3s"}}}}}},
                {"action":{"castSpell":{"spellId":{"spellId":10901},"target":{"type":"FriendlyPlayer"}}}}
            ]),
        );
        let result = run_value(&input);
        let log = result["logs"].as_str().unwrap();
        assert_eq!(action_total(&result, 10929, "casts"), 2.0, "{log}");
        assert!(
            log.contains("[Friendly player 1] {SpellID: 10929} tick"),
            "{log}"
        );
        assert!(
            log.contains("[Friendly player 1] {SpellID: 10901} Shield"),
            "{log}"
        );
        assert!(log
            .lines()
            .any(|s| s.contains("{SpellID: 10929} tick") && !s.contains("Friendly player")));
    }

    #[test]
    fn shield_uses_the_client_duration_and_regular_cooldown() {
        let input = request("holy-priest", 20.0, json!([maintain(10901, 2, 0)]));
        let result = run_value(&input);
        assert_eq!(
            action_total(&result, 10901, "casts"),
            2.0,
            "{}",
            result["logs"]
        );
    }

    #[test]
    fn cast_time_and_instant_tick_spells_respect_each_application() {
        for (class, spell, seconds) in [
            ("restoration-druid", 9858, 12.0),
            ("restoration-shaman", 1239243, 12.0),
        ] {
            let input = request(class, seconds, json!([maintain(spell, 2, 0)]));
            let result = run_value(&input);
            let log = result["logs"].as_str().unwrap();
            assert_eq!(
                action_total(&result, i64::from(spell), "casts"),
                2.0,
                "{log}"
            );
            for player in 1..=2 {
                assert!(
                    log.contains(&format!(
                        "[Friendly player {player}] {{SpellID: {spell}}} tick"
                    )),
                    "{log}"
                );
            }
        }
    }

    #[test]
    fn innervate_goes_to_one_friend_and_respects_its_cooldown() {
        let input = request("restoration-druid", 40.0, json!([maintain(29166, 2, 0)]));
        let result = run_value(&input);
        let log = result["logs"].as_str().unwrap();
        assert_eq!(action_total(&result, 29166, "casts"), 1.0);
        assert!(
            log.contains("[Friendly player 1] Aura gained: {SpellID: 29166}"),
            "{log}"
        );
        assert!(!log.contains("(#1)] Aura gained: {SpellID: 29166}"));
    }

    #[test]
    fn aura_checks_read_the_friendly_player_independently() {
        let ally = json!({"type":"FriendlyPlayer"});
        let effect = json!({"sourceUnit":ally,"auraId":{"spellId":10929}});
        let input = request(
            "holy-priest",
            9.0,
            json!([
                {"action":{"castSpell":{"spellId":{"spellId":10929},"target":ally},
                    "condition":{"auraIsInactive":effect}}},
                {"action":{"castSpell":{"spellId":{"spellId":10929},"target":{"type":"Self"}},
                    "condition":{"and":{"vals":[
                        {"auraIsActive":effect},
                        {"cmp":{"op":"OpGt","lhs":{"auraRemainingTime":effect},"rhs":{"const":{"val":"10s"}}}},
                        {"auraIsInactive":{"auraId":{"spellId":10929},"sourceUnit":{"type":"Self"}}}
                    ]}}}}
            ]),
        );
        let result = run_value(&input);
        let log = result["logs"].as_str().unwrap();
        assert_eq!(action_total(&result, 10929, "casts"), 2.0, "{log}");
        assert_eq!(
            log.matches("[Friendly player 1] {SpellID: 10929} tick")
                .count(),
            3
        );
        assert!(log
            .lines()
            .any(|s| s.contains("{SpellID: 10929} tick") && !s.contains("Friendly player")));
    }

    #[test]
    fn weakened_soul_limits_recasts_on_the_same_friend() {
        let input = request(
            "holy-priest",
            20.0,
            json!([
                {"action":{"castSpell":{"spellId":{"spellId":10901},"target":{"type":"FriendlyPlayer"}}}}
            ]),
        );
        let result = run_value(&input);
        assert_eq!(
            action_total(&result, 10901, "casts"),
            2.0,
            "{}",
            result["logs"]
        );
    }

    #[test]
    fn legacy_player_still_means_self_and_does_not_fill_ally_slots() {
        let mut input = request(
            "holy-priest",
            7.0,
            json!([
                {"action":{"castSpell":{"spellId":{"spellId":10929},"target":{"type":"Player"}},
                    "condition":{"cmp":{"op":"OpLt","lhs":{"currentTime":{}},"rhs":{"const":{"val":"1s"}}}}}},
                maintain(10929,1,0)
            ]),
        );
        let legacy = run_value(&input);
        assert_eq!(action_total(&legacy, 10929, "casts"), 2.0);
        rotation_of(&mut input)["priorityList"][0]["action"]["castSpell"]["target"]["type"] =
            json!("Self");
        let explicit = run_value(&input);
        assert_eq!(legacy["logs"], explicit["logs"]);
    }

    #[test]
    fn refuses_self_only_and_harmful_spells_on_an_ally() {
        for spell in [19243, 10947] {
            let input = request(
                "holy-priest",
                5.0,
                json!([
                    {"action":{"castSpell":{"spellId":{"spellId":spell},"target":{"type":"FriendlyPlayer"}}}}
                ]),
            );
            if let Ok(prepared) = prepare(&serde_json::to_vec(&input).unwrap(), "rust") {
                assert!(check_prepared(&prepared).is_err(), "{spell}");
            }
        }
    }

    #[test]
    fn rejects_invalid_maintenance() {
        for rule in [
            maintain(9841, 0, 0),
            maintain(9841, 40, 0),
            maintain(9841, 2, -1),
            maintain(9841, 1, 15000),
            maintain(25297, 1, 0),
            maintain(1238215, 1, 0),
            maintain(999999, 1, 0),
        ] {
            let input = request("restoration-druid", 9.0, json!([rule]));
            if let Ok(prepared) = prepare(&serde_json::to_vec(&input).unwrap(), "rust") {
                assert!(check_prepared(&prepared).is_err(), "{rule}");
            }
        }
    }
}

/// One action's total of a result key, over its targets.
fn action_total(result: &Value, spell: i64, key: &str) -> f64 {
    player(result)["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"]["spellId"] == spell)
        .flat_map(|action| action["targets"].as_array().unwrap())
        .map(|target| target[key].as_f64().unwrap_or(0.0))
        .sum()
}

/// The `BaseHealing` of each of a spell's heals in the first fight's log, in order.
fn base_healing(result: &Value, spell: i64) -> Vec<f64> {
    let marker = format!("{{SpellID: {spell}}} [DEBUG]");
    result["logs"]
        .as_str()
        .unwrap()
        .lines()
        .filter(|line| line.contains(&marker))
        .map(|line| {
            let at = line.find("BaseHealing:").unwrap() + "BaseHealing:".len();
            line[at..].split(',').next().unwrap().parse().unwrap()
        })
        .collect()
}

/// The 31/18 Holy Paladin on push 113554's tree with Oath of Light (1328548) and Boundless Light
/// 2/2, on 284 healing power, sworn on the heal target before the pull and again when under five
/// seconds are left. The Oath adds its flat bonus to the heal's base amount, before healing power
/// (the Greater Blessing of Light's 400 and 115 were the same numbers): Holy Light 600, Flash of
/// Light 350 and Holy Shock 600 at level 60 after December 15. While the
/// Oath is up a heal reaches its holder, the tank, with the tank's share of the party's hits
/// (`party_damage::tank_share`, 5 in 9), and only those heals carry the bonus: the rest are a
/// plain roll.
#[test]
fn holy_paladin_oath_of_light_adds_its_bonus_to_the_three_heals() {
    let result = run("holy-paladin");
    logs(
        "holy-paladin",
        &result,
        &[
            // Sworn three seconds before the pull without spending mana.
            "Casting {SpellID: 1328548} (Cost = 0.000, Cast Time = 0s, GCD = 1.5s",
            "Aura gained: {SpellID: 1328548}",
        ],
    );
    let mut bare = request_value("holy-paladin");
    let rotation = rotation_of(&mut bare);
    rotation["prepullActions"] = json!([]);
    rotation["priorityList"].as_array_mut().unwrap().remove(1);
    let bare = run_value(&bare);
    assert!(!bare["logs"].as_str().unwrap().contains("1328548"));

    // Check each heal's roll, including the coefficient on healing power and the holder's bonus.
    let prepared = prepare(&forever_request("holy-paladin"), "rust").unwrap();
    let prepared = serde_json::to_value(&prepared).unwrap();
    let heals = prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "paladin_heals")
        .unwrap();
    // December 15 bonuses are flat and independent of healing power.
    for (spell, coefficient, bonus) in [
        (10329, 0.714, 600.0),
        (19943, 0.429, 350.0),
        (25903, 0.429, 600.0),
    ] {
        let rank = heals["ranks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|rank| rank["spell_id"] == spell)
            .unwrap();
        let (min, max) = (rank["min"].as_f64().unwrap(), rank["max"].as_f64().unwrap());
        let swore = base_healing(&result, spell);
        let bare = base_healing(&bare, spell);
        assert!(!swore.is_empty() && !bare.is_empty(), "{spell}");
        assert!(
            bare.iter().any(|&base| base != bare[0]),
            "{spell}: identical base heals"
        );
        let in_range = |base: f64, plus: f64| {
            (min - 0.1..=max + 0.1).contains(&(base - coefficient * 284.0 - plus))
        };
        // Without the Oath's cast every heal is a plain roll.
        for &base in &bare {
            assert!(in_range(base, 0.0), "{spell} without the Oath: {base}");
        }
        // With it, a heal is the tank's (the bonus on its roll) or another player's (a plain
        // roll), the tank's about 5 in 9 of them.
        let (mut tank, mut others) = (0, 0);
        for &base in &swore {
            if in_range(base, bonus) {
                tank += 1;
            } else {
                assert!(in_range(base, 0.0), "{spell} with the Oath: {base}");
                others += 1;
            }
        }
        assert!(
            tank > 0 && others > 0,
            "{spell}: {tank} tank heals, {others} others"
        );
        let share = f64::from(tank) / f64::from(tank + others);
        // The two spammable heals supply enough casts in this one fight to check the share.
        if spell != 25903 {
            assert!(
                (0.3..=0.8).contains(&share),
                "{spell}: the tank's share {share}"
            );
        }
    }
}

/// Boundless Light's Holy Shock heal crit holds only on an ally without the Oath: while the
/// paladin's Oath is up, the Holy Shock heals that reach the tank (5 in 9 of them) lose its 30
/// points of crit and the rest keep it, so the heal crits about 17 points less often. The Oath's
/// bonuses on the tank's heals outweigh that lost crit and its mana, so healing per second rises.
#[test]
fn oath_of_light_takes_boundless_lights_crit_off_the_holy_shock_heal() {
    let sworn = run("holy-paladin");
    let mut bare = request_value("holy-paladin");
    let rotation = rotation_of(&mut bare);
    rotation["prepullActions"] = json!([]);
    rotation["priorityList"].as_array_mut().unwrap().remove(1);
    let bare = run_value(&bare);
    let crit_share = |result: &Value| {
        let crits = action_total(result, 25903, "crits");
        crits / (crits + action_total(result, 25903, "hits"))
    };
    let (with, without) = (crit_share(&sworn), crit_share(&bare));
    assert!(
        (0.12..=0.22).contains(&(without - with)),
        "Holy Shock crits {with} with the Oath, {without} without"
    );
    let hps = |result: &Value| player(result)["hps"]["avg"].as_f64().unwrap();
    assert!(
        hps(&sworn) > hps(&bare) * 1.1,
        "{} {}",
        hps(&sworn),
        hps(&bare)
    );
    // The Oath is no heal: one cast every five minutes at most, and it heals nothing itself.
    assert_eq!(action_total(&sworn, 1328548, "healing"), 0.0);
    assert!(action_total(&sworn, 1328548, "casts") >= 300.0);
    golden("holy-paladin", &sworn);
}

/// An Oath cast on any unit but the player swears it on an ally the sim does not model. It
/// replaces the Oath on the player, whose heals then carry no bonus.
#[test]
fn an_oath_sworn_on_another_unit_bonuses_nothing() {
    let mut request = request_value("holy-paladin");
    let rotation = rotation_of(&mut request);
    // The prepull swears it at the first target, an ally elsewhere, and nothing swears it on
    // the player.
    rotation["prepullActions"][0]["action"] = json!({
        "castSpell": {"spellId": {"spellId": 1328548}}
    });
    rotation["priorityList"].as_array_mut().unwrap().remove(1);
    let elsewhere = run_value(&request);
    assert!(elsewhere["logs"]
        .as_str()
        .unwrap()
        .contains("Completed cast {SpellID: 1328548}"));
    assert!(!elsewhere["logs"]
        .as_str()
        .unwrap()
        .contains("Aura gained: {SpellID: 1328548}"));
    // Rank 4 rolls 738 to 798, with 0.429 times the paladin's 284 healing power.
    let shocks = base_healing(&elsewhere, 25903);
    assert!(!shocks.is_empty());
    let power = 0.429 * 284.0;
    let radius = 768.0 * f64::from(0.078947365_f32) / 2.0;
    assert!(shocks
        .iter()
        .all(|heal| (heal - power - 768.0).abs() <= radius + 0.05));
}
