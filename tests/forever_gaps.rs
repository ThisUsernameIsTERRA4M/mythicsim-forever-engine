//! Production requests the Rust engine used to refuse, which then ran in the Go engine
//! (fixtures/forever-gaps): each prepares under Forever's rules, passes the gate and runs, and
//! the effect it lacked acts.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

#[path = "support/paladin_113554.rs"]
mod paladin_113554;
#[path = "support/rogue_113483.rs"]
mod rogue_113483;
#[path = "support/shaman_layout.rs"]
mod shaman_layout;
#[path = "support/warrior_trees_20261104.rs"]
mod warrior_trees_20261104;

/// The paladin requests recorded with push 113554's talent tree.
const RECORDED_IN_113554: &[&str] = &[
    "retribution-paladin-swap-dark-iron-sunderer",
    "protection-paladin-quel-serrar",
    "retribution-paladin-swap-without-crowd-pummeler",
    "protection-paladin-change-target-casts",
];

fn request(name: &str) -> Value {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/forever-gaps"
    ))
    .join(format!("{name}.request.json"));
    let mut request = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    // A paladin's talents read in push 113554's tree, which Forever's rules prepare. A request
    // recorded since that push is in its tree already.
    if !RECORDED_IN_113554.contains(&name) {
        paladin_113554::forever_request(&mut request);
    }
    // A rogue's talents read in push 113483's trees.
    rogue_113483::forever_request(&mut request);
    // The Warrior fixtures' talents are the old tree's, which Forever's rules read in the client's
    // order since the notes of 2 November (no test here prepares a Warrior under the reference).
    warrior_trees_20261104::forever_request(&mut request);
    request
}

/// The fixtures' Druid talents in hotfix push 113531's order, which Forever's rules read: the
/// recorded strings are refused there (tests/hotfix_113554.rs).
fn forever_talents(name: &str) -> Option<&'static str> {
    match name {
        "feral-bear-druid-thorns" => Some("-5500033212310212551-055"),
        "feral-druid-swap-heart-of-wyrmthalak" => Some("050022-55000032023012125001-055"),
        _ => None,
    }
}

fn prepared(name: &str, rules: Rules) -> Value {
    let mut request = request(name);
    if let (Rules::Forever, Some(talents)) = (rules, forever_talents(name)) {
        request["raid"]["parties"][0]["players"][0]["talentsString"] = Value::from(talents);
    }
    // A shaman's talents read in the launch client's order under Forever's rules.
    if rules == Rules::Forever {
        shaman_layout::forever_request(&mut request);
    }
    prepare_json_with(request.to_string().as_bytes(), "rust", rules).unwrap()
}

fn kinds(prepared: &Value) -> Vec<&str> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|effect| effect["kind"].as_str().unwrap())
        .collect()
}

/// The request under Forever's rules passes the gate; the player's metrics of one run.
fn run(name: &str) -> (Value, Value) {
    let value = prepared(name, Rules::Forever);
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|error| panic!("{name}: {error:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    let player = result["raidMetrics"]["parties"][0]["players"][0].clone();
    assert!(player["dps"]["avg"].as_f64().unwrap() > 0.0, "{name}");
    (value, player)
}

/// Casts, damage and healing of the player's action with this spell and tag.
fn action(player: &Value, spell_id: i64, tag: i64) -> (f64, f64, f64) {
    let mut totals = (0.0, 0.0, 0.0);
    for action in player["actions"].as_array().unwrap() {
        let id = &action["id"];
        if id["spellId"].as_i64() != Some(spell_id) || id["tag"].as_i64().unwrap_or(0) != tag {
            continue;
        }
        for target in action["targets"].as_array().unwrap() {
            totals.0 += target["casts"].as_f64().unwrap_or(0.0);
            totals.1 += target["damage"].as_f64().unwrap_or(0.0);
            totals.2 += target["healing"].as_f64().unwrap_or(0.0);
        }
    }
    totals
}

/// A seal twisting tank: Seal of Light (20349) heals the paladin off its 15 PPM manager
/// (20340), and its judgement puts up Judgement of Light (20346). Go's exporter describes
/// neither.
#[test]
fn seal_of_light_heals_a_tank_and_judges_light() {
    let name = "protection-paladin-seal-of-light";
    // The recorded talents, which the reference reads in Go's order.
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("fixtures/forever-gaps/{name}.request.json"));
    let recorded = fs::read(path).unwrap();
    let reference = prepare_json_with(&recorded, "rust", Rules::GoReference).unwrap();
    assert!(!kinds(&reference).contains(&"seal_of_light"));
    let (value, player) = run(name);
    let kinds = kinds(&value);
    assert!(kinds.contains(&"seal_of_light"), "{kinds:?}");
    assert!(kinds.contains(&"judgement_of_light"), "{kinds:?}");
    assert!(action(&player, 20349, 0).0 > 0.0, "Seal of Light casts");
    assert!(action(&player, 20340, 0).2 > 0.0, "Seal of Light heals");
    assert!(
        action(&player, 20346, 0).0 > 0.0,
        "Judgement of Light casts"
    );
}

/// A tank's own Retribution Aura rank 2 (10298): the cast turns the aura on, and the shield
/// (tag 2) strikes back at the target's landed swings.
#[test]
fn a_tanks_own_retribution_aura_strikes_back() {
    let (value, player) = run("protection-paladin-retribution-aura");
    assert!(kinds(&value).contains(&"paladin_aura_cast"));
    assert_eq!(action(&player, 10298, 0).0, 50.0, "one cast per iteration");
    assert!(action(&player, 10298, 2).1 > 0.0, "the shield's damage");
}

/// Thunder Clap beside a permanent slow in its exclusive category runs, its bid raised over
/// the slow it shares the category with.
#[test]
fn thunder_clap_beside_a_permanent_slow_runs() {
    let (_, player) = run("protection-warrior-thunder-clap");
    assert!(action(&player, 11581, 0).0 > 0.0, "Thunder Clap casts");
}

/// Manual Crowd Pummeler openers that move Windfury Weapon to the swap weapon, against the
/// party's Windfury Totem.
#[test]
fn a_windfury_weapon_swap_runs() {
    let (value, _) = run("enhancement-shaman-windfury-swap");
    assert!(kinds(&value).contains(&"windfury_weapon"));
}

/// Retribution swaps from the Manual Crowd Pummeler onto weapons with procs of their own.
#[test]
fn retribution_swaps_onto_weapons_with_procs_run() {
    run("retribution-paladin-swap-blade-of-hanna");
    let (_, player) = run("retribution-paladin-swap-sulfuras");
    assert!(action(&player, 21162, 0).1 > 0.0, "Sulfuras's Fireball");
}

/// The gain of the player's resource row with this spell and type.
fn resource_gain(player: &Value, spell_id: i64, kind: &str) -> f64 {
    player["resources"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["id"]["spellId"].as_i64() == Some(spell_id) && row["type"] == kind)
        .map(|row| row["gain"].as_f64().unwrap_or(0.0))
        .sum()
}

/// Vampiric Embrace (15286): the cast on its cooldown puts the debuff up, and a batch window
/// after each Shadow hit or tick on the target the priest gains health. Go's exporter leaves
/// the cast unknown.
#[test]
fn vampiric_embrace_heals_the_priest() {
    let name = "shadow-priest-vampiric-embrace";
    assert!(!kinds(&prepared(name, Rules::GoReference)).contains(&"vampiric_embrace"));
    let (value, player) = run(name);
    assert!(kinds(&value).contains(&"vampiric_embrace"));
    assert!(action(&player, 15286, 0).0 > 50.0, "Vampiric Embrace casts");
    assert!(resource_gain(&player, 15286, "ResourceTypeHealth") > 0.0);
}

/// A strict sequence among the prepull actions takes control of the rotation, whose first
/// step waits on a time condition: each step casts once a fight.
#[test]
fn a_prepull_strict_sequence_runs_its_steps_once() {
    let (_, player) = run("shadow-priest-prepull-sequence");
    for spell in [20554, 14751, 1309636] {
        assert_eq!(action(&player, spell, 0).0, 50.0, "spell {spell}");
    }
}

/// Sequence steps with conditions of their own, as strict sequences have.
#[test]
fn sequence_steps_carry_conditions() {
    run("marksmanship-hunter-sequence-conditions");
}

/// Fourteen stat auras, more than the 4,096 combinations preparation used to read.
#[test]
fn fourteen_stat_auras_prepare() {
    let (value, _) = run("enhancement-shaman-many-stat-auras");
    assert!(kinds(&value).contains(&"stat_auras"));
}

/// A condition on a spell value that Go builds only for a known spell, which preparation used
/// to leave to the Go exporter.
#[test]
fn spell_values_fold_as_go_builds_them() {
    // The rotation's conditions read Light's Vigil on the enemy, which push 113554 makes friendly
    // only; Forever's rules do not model its party heal yet and refuse the rotation that reaches
    // it, so the fold is checked under the reference's rules.
    let name = "retribution-paladin-spell-value-fold";
    // Without the Manual Crowd Pummeler opener, an item swap the reference does not prepare.
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("fixtures/forever-gaps/{name}.request.json"));
    let mut request_without_swap: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let player = &mut request_without_swap["raid"]["parties"][0]["players"][0];
    player.as_object_mut().unwrap().remove("itemSwap");
    player["rotation"]["priorityList"]
        .as_array_mut()
        .unwrap()
        .drain(..2);
    let value = prepare_json_with(
        request_without_swap.to_string().as_bytes(),
        "rust",
        Rules::GoReference,
    )
    .unwrap();
    let prepared: PreparedV2 = serde_json::from_value(value).unwrap();
    check_prepared(&prepared).unwrap_or_else(|error| panic!("{name}: {error:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    assert!(
        result["raidMetrics"]["parties"][0]["players"][0]["dps"]["avg"]
            .as_f64()
            .unwrap()
            > 0.0
    );

    match prepare_json_with(request(name).to_string().as_bytes(), "rust", Rules::Forever) {
        Err(forever_engine::PrepareError::Refused(refusal)) => assert!(
            refusal
                .reason
                .contains("Light's Vigil on an ally (push 113554) is unsupported"),
            "{}",
            refusal.reason
        ),
        other => panic!("{:?}", other.map(|_| ())),
    }
}

/// A demon's mana percent and aura time read in the warlock's rotation, and an aura time
/// without an aura, which Go builds no value for.
#[test]
fn pet_and_missing_aura_values_run() {
    run("demonology-warlock-pet-values");
    run("demonology-warlock-pet-aura-time");
    run("combat-rogue-aura-value-without-aura");
}

/// Stormcaller's Garb (3): Lightning Bolt, Chain Lightning, Overload and Shock hits give
/// Stormcaller's Wrath (26121).
#[test]
fn stormcallers_garb_procs_its_wrath() {
    let (value, player) = run("enhancement-shaman-stormcallers-garb");
    assert!(value["effects"]
        .as_array()
        .unwrap()
        .iter()
        .any(|effect| effect["kind"] == "spell_data_stat_proc"
            && effect["aura"] == "Stormcaller's Wrath"));
    let uptime = player["auras"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|aura| aura["id"]["spellId"].as_i64() == Some(26121))
        .map(|aura| aura["uptimeSecondsAvg"].as_f64().unwrap_or(0.0))
        .sum::<f64>();
    assert!(uptime > 0.0, "Stormcaller's Wrath uptime");
}

/// The Bear's Swipe (1264502) with three targets up cleaves them.
#[test]
fn a_bears_swipe_cleaves_three_targets() {
    let (_, player) = run("hunter-bear-swipe-three-targets");
    let pet = &player["pets"][0];
    assert!(action(pet, 1264502, 0).1 > 0.0, "Swipe damage");
}

/// Item swaps the second worker's sims carried: Frostbrand Weapon on the swap weapon, whose
/// chances follow the weapon in the hand; Heart of Wyrmthalak's proc manager, which a swap
/// rebuilds; and a swap weapon with Fiery Weapon, whose proc holds while a hand carries it.
#[test]
fn swaps_with_weapon_procs_run() {
    run("enhancement-shaman-frostbrand-swap");
    run("feral-druid-swap-heart-of-wyrmthalak");
    let (_, player) = run("enhancement-shaman-swap-fiery-weapon");
    assert!(action(&player, 13897, 0).1 > 0.0, "Fiery Weapon damage");
}

/// The raid's Judgement of Light on each of three targets, each with metrics of its own.
#[test]
fn judgement_of_light_runs_on_several_targets() {
    run("protection-paladin-judgement-of-light-three-targets");
}

/// This tank wears Skullflame Shield. The leech hits the attacker, while the second
/// equip effect deals Fire damage to every enemy around the wearer.
#[test]
fn skullflame_shield_keeps_drain_life_and_hits_all_three_targets() {
    let (input, player) = run("protection-paladin-judgement-of-light-three-targets");
    assert!(action(&player, 18817, 0).1 > 0.0, "Drain Life");
    let flame = input["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["trigger_aura"] == "Skullflame Shield - Flamestrike")
        .expect("Flamestrike listener");
    assert_eq!(flame["struck"], true);
    assert_eq!(flame["proc_chance"], 0.02);
    assert_eq!(flame["average"], 115.0);
    let spread = flame["variance"].as_f64().unwrap() * 115.0;
    assert!((spread - 50.0).abs() < 0.001, "90 to 140 Fire");
    assert_eq!(flame["area"]["splits"], false);
    let hit = player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["id"]["spellId"] == 18818)
        .expect("Flamestrike damage");
    assert_eq!(hit["spellSchool"], 4);
    let targets = hit["targets"].as_array().unwrap();
    assert_eq!(
        targets
            .iter()
            .filter(|t| t["damage"].as_f64().unwrap_or_default() > 0.0)
            .count(),
        3
    );
}

/// The mana percent of a demon the fight never summons reads its full bar, as Go's reset leaves
/// it.
#[test]
fn an_unsummoned_pets_mana_percent_is_full() {
    run("demonology-warlock-unsummoned-pet-mana");
}

/// A request edited in place: its JSON text with each replacement made, which must change it.
fn edited(name: &str, replacements: &[(&str, &str)]) -> Value {
    let mut text = request(name).to_string();
    for (from, to) in replacements {
        assert!(text.contains(from), "{name} has no {from}");
        text = text.replace(from, to);
    }
    serde_json::from_str(&text).unwrap()
}

/// Prepares an edited request under Forever's rules and checks that it passes the gate and runs.
fn run_request(value: &Value) -> Value {
    let prepared = prepare_json_with(value.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    let prepared: PreparedV2 = serde_json::from_value(prepared).unwrap();
    check_prepared(&prepared).unwrap_or_else(|error| panic!("{error:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    result["raidMetrics"]["parties"][0]["players"][0].clone()
}

/// The raw mana of a demon the fight never summons is its full bar, as Go's reset leaves it:
/// the Imp's 662 is below 700 and above 600, so Life Tap (11689) casts far more often under the
/// first condition.
#[test]
fn an_unsummoned_pets_mana_is_its_full_bar() {
    let pet_mana = |threshold: &str| {
        edited(
            "demonology-warlock-unsummoned-pet-mana",
            &[
                (
                    r#""currentManaPercent":{"sourceUnit":{"owner":{"type":"Self"},"type":"Pet"}}"#,
                    r#""currentMana":{"sourceUnit":{"owner":{"type":"Self"},"type":"Pet"}}"#,
                ),
                (r#""val":"20%""#, threshold),
            ],
        )
    };
    let below = run_request(&pet_mana(r#""val":"700""#));
    let above = run_request(&pet_mana(r#""val":"600""#));
    assert!(action(&below, 11689, 0).0 > 10.0 * action(&above, 11689, 0).0);
}

/// A prepull strict sequence whose step reads an aura: the step conditions are read with the
/// priority list's, and each step casts once a fight.
#[test]
fn a_prepull_sequence_step_may_read_an_aura() {
    let value = edited(
        "shadow-priest-prepull-sequence",
        &[(
            r#""condition":{"cmp":{"lhs":{"currentTime":{}},"op":"OpGt","rhs":{"const":{"val":"0s"}}}}"#,
            r#""condition":{"not":{"val":{"auraIsActive":{"auraId":{"spellId":15473}}}}}"#,
        )],
    );
    let player = run_request(&value);
    for spell in [20554, 14751, 1309636] {
        assert_eq!(action(&player, spell, 0).0, 50.0, "spell {spell}");
    }
}

/// Casts of the player's action with this item.
fn item_casts(player: &Value, item_id: i64) -> f64 {
    player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"]["itemId"].as_i64() == Some(item_id))
        .flat_map(|action| action["targets"].as_array().unwrap())
        .map(|target| target["casts"].as_f64().unwrap_or(0.0))
        .sum()
}

/// The exported effects of a kind.
fn effects<'a>(prepared: &'a Value, kind: &str) -> Vec<&'a Value> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|effect| effect["kind"] == kind)
        .collect()
}

/// Darkmantle Armor (4): the rogue's landed melee hits roll for 20 energy (27787).
#[test]
fn darkmantle_armor_gains_energy() {
    let (value, player) = run("combat-rogue-darkmantle-armor");
    assert!(kinds(&value).contains(&"energy_proc"));
    assert!(resource_gain(&player, 27787, "ResourceTypeEnergy") > 0.0);
}

/// Riposte (14251) runs without a tank under Forever's rules, beside Darkmantle Armor.
#[test]
fn riposte_runs_without_a_tank() {
    let (value, _) = run("combat-rogue-darkmantle-riposte");
    assert!(kinds(&value).contains(&"riposte"));
}

/// Pummel (6554) in a Warrior's rotation casts.
#[test]
fn pummel_casts() {
    let (value, player) = run("dps-warrior-pummel");
    assert!(kinds(&value).contains(&"pummel"));
    assert!(action(&player, 6554, 0).0 > 0.0, "Pummel casts");
}

/// Battlegear of Heroism (4) restores health and rage on a melee hit.
#[test]
fn battlegear_of_heroism_procs() {
    let (value, _) = run("dps-warrior-battlegear-of-heroism");
    assert!(kinds(&value).contains(&"health_rage_proc"));
}

/// The Elements (5) puts up The Furious Storm off the shaman's spells.
#[test]
fn the_furious_storm_procs_for_any_spec() {
    let (value, _) = run("elemental-shaman-the-elements");
    assert!(effects(&value, "spell_data_stat_proc")
        .iter()
        .any(|effect| effect["aura"] == "The Furious Storm"));
}

/// A bonus against demons is inert against a target of another type.
#[test]
fn a_mob_type_bonus_against_another_type_is_inert() {
    run("demonology-warlock-mob-type-bonus");
}

/// Battle Squawk in a fight that outlasts it: its melee speed comes off when it expires.
#[test]
fn battle_squawk_expires() {
    let (value, _) = run("combat-rogue-battle-squawk");
    assert!(kinds(&value).contains(&"battle_squawk"));
}

/// The Warlock's assigned curse at all targets.
#[test]
fn the_assigned_curse_runs() {
    run("demonology-warlock-assigned-curse");
}

/// Swaps onto Thunderfury, onto gear that changes the crit the player takes, and onto the
/// Runeblade of Baron Rivendare, whose Unholy Aura (17625) restores health.
#[test]
fn retribution_swaps_onto_thunderfury_and_runeblade_run() {
    let (value, _) = run("retribution-paladin-swap-thunderfury");
    assert!(kinds(&value).contains(&"thunderfury"));
    run("retribution-paladin-swap-crit-taken");
    let (value, player) = run("retribution-paladin-swap-runeblade");
    assert!(kinds(&value).contains(&"health_regen_aura"));
    assert!(resource_gain(&player, 17625, "ResourceTypeHealth") > 0.0);
}

/// The talisman regenerates health while equipped. Regent's Veil did too (15 per 5 sec) until
/// the item pass of 14 December 2026 gave it 1% hit instead: worn alone or beside the talisman
/// it adds none.
#[test]
fn onyxia_items_regenerate_health_while_equipped() {
    let mut base = request("protection-warrior-fire-hardened-hauberk");
    base["encounter"]["duration"] = json!(120);
    base["encounter"]["durationVariation"] = json!(0);
    base["simOptions"] = json!({"iterations": 1, "randomSeed": "42"});
    for (talisman, veil) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut request = base.clone();
        let items = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
            .as_array_mut()
            .unwrap();
        if talisman {
            items.push(json!({"id": 18406}));
        }
        if veil {
            let cloak = items.iter_mut().find(|slot| slot["id"] == 281319).unwrap();
            *cloak = json!({"id": 278550});
        }
        let value =
            prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
        let prepared: PreparedV2 = serde_json::from_value(value).unwrap();
        check_prepared(&prepared).unwrap();
        let result = simulate_prepared(&prepared).unwrap().result;
        let resources = result["raidMetrics"]["parties"][0]["players"][0]["resources"]
            .as_array()
            .unwrap();
        for (item, equipped, per_five) in [(18406, talisman, 12.0), (278550, false, 0.0)] {
            let health = resources
                .iter()
                .find(|row| row["type"] == "ResourceTypeHealth" && row["id"]["itemId"] == item);
            assert_eq!(health.is_some(), equipped, "item {item}");
            if let Some(health) = health {
                assert_eq!(health["events"], 59);
                let gain = health["gain"].as_f64().unwrap();
                let actual = health["actualGain"].as_f64().unwrap();
                assert!((gain - 59.0 * 2.02 * per_five / 5.0).abs() < 1e-6);
                assert!(
                    actual > 0.0 && actual <= gain + 1e-8,
                    "item {item}: actual {actual}, attempted {gain}"
                );
            }
        }
    }
}

/// Sporebloom Bracers' 30 HP5 only ticks while the encounter is in a swamp.
#[test]
fn sporebloom_health_per_five_requires_a_swamp() {
    let mut input = request("protection-warrior-fire-hardened-hauberk");
    input["encounter"]["duration"] = json!(12);
    input["encounter"]["durationVariation"] = json!(0);
    input["simOptions"] = json!({"iterations": 1, "randomSeed": "42"});
    input["raid"]["parties"][0]["players"][0]["equipment"]["items"][5] = json!({"id": 278250});
    for (areas, expected) in [(json!([]), false), (json!(["AreaTypeSwamp"]), true)] {
        input["encounter"]["areaTypes"] = areas;
        let prepared =
            prepare_json_with(input.to_string().as_bytes(), "sporebloom", Rules::Forever).unwrap();
        let prepared: PreparedV2 = serde_json::from_value(prepared).unwrap();
        let result = simulate_prepared(&prepared).unwrap().result;
        let resources = result["raidMetrics"]["parties"][0]["players"][0]["resources"]
            .as_array()
            .unwrap();
        let row = resources
            .iter()
            .find(|r| r["type"] == "ResourceTypeHealth" && r["id"]["itemId"] == 278250);
        assert_eq!(row.is_some(), expected);
        if let Some(row) = row {
            assert_eq!(row["events"], 5);
            assert!((row["gain"].as_f64().unwrap() - 60.6).abs() < 1e-6);
        }
    }
}

/// The Gorilla's Thunderstomp (1264455) strikes every target of a five-target fight.
#[test]
fn thunderstomp_strikes_several_targets() {
    let (value, _) = run("hunter-gorilla-thunderstomp");
    assert!(effects(&value, "hunter_pet_strike")
        .iter()
        .any(|effect| effect["spell_id"] == 1264455 && effect["cleave_targets"] == 4));
}

/// A prepull reference to a group whose one action moves to a variable's range.
#[test]
fn a_prepull_group_reference_moves() {
    run("hunter-prepull-group-move");
}

/// Fire Hardened Hauberk (6972) gains rage on use, once a fight, and Orb of Soran'ruk's heal
/// over time stays unused as in Go.
#[test]
fn on_use_rage_and_an_unused_heal_over_time_run() {
    let (value, player) = run("protection-warrior-fire-hardened-hauberk");
    assert!(effects(&value, "energize_on_use")
        .iter()
        .any(|effect| effect["power"] == "rage"));
    assert_eq!(item_casts(&player, 6972), 50.0);
    let (_, player) = run("demonology-warlock-orb-of-soranruk");
    assert_eq!(item_casts(&player, 6898), 0.0);
}

/// Sequence steps cast Curse of the Elements (1311680) at the next target.
#[test]
fn sequence_steps_cast_at_another_target() {
    let (_, player) = run("demonology-warlock-sequence-other-targets");
    let on_second = player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"]["spellId"] == 1311680)
        .filter_map(|action| action["targets"].get(1))
        .map(|target| target["casts"].as_f64().unwrap_or(0.0))
        .sum::<f64>();
    assert!(on_second > 0.0);
}

/// The casts of the player's action with this spell on each target.
fn casts_by_target(player: &Value, spell_id: i64) -> Vec<f64> {
    let mut casts = Vec::new();
    for action in player["actions"].as_array().unwrap() {
        if action["id"]["spellId"] != spell_id {
            continue;
        }
        for (position, target) in action["targets"].as_array().unwrap().iter().enumerate() {
            if casts.len() <= position {
                casts.resize(position + 1, 0.0);
            }
            casts[position] += target["casts"].as_f64().unwrap_or(0.0);
        }
    }
    casts
}

/// A Balance Druid moves to the next target once Moonfire (9835) and Insect Swarm (24977) are up,
/// so both dots land on all five targets.
#[test]
fn a_change_of_target_in_the_priority_list_moves_the_dots() {
    let (_, player) = run("balance-druid-change-target");
    for spell in [9835, 24977] {
        let casts = casts_by_target(&player, spell);
        assert!(
            casts.len() >= 5 && casts[..5].iter().all(|&count| count > 0.0),
            "spell {spell}: {casts:?}"
        );
    }
}

/// A strict sequence changes target between its Curses of the Elements (1311680), then stays on
/// the last target it moved to, where Hellfire (11684) is cast. The warlock stands at 8 yards,
/// inside Hellfire's 10.
#[test]
fn a_change_of_target_in_a_strict_sequence_moves_the_casts() {
    let player = run_request(&edited(
        "demonology-warlock-sequence-change-target",
        &[("\"distanceFromTarget\":25", "\"distanceFromTarget\":8")],
    ));
    let curses = casts_by_target(&player, 1311680);
    assert!(curses.len() >= 5 && curses[4] > 0.0, "{curses:?}");
    let hellfire = casts_by_target(&player, 11684);
    assert!(hellfire.len() >= 5 && hellfire[4] > 0.0, "{hellfire:?}");
}

/// Hellfire Effect reaches 10 yards (EffectRadiusIndex 13), so under Forever's rules the
/// channel does not start from the request's 25: the sequence stalls on it and nothing burns.
#[test]
fn hellfire_does_not_start_beyond_ten_yards() {
    let (_, player) = run("demonology-warlock-sequence-change-target");
    let hellfire: f64 = casts_by_target(&player, 11684).iter().sum();
    assert_eq!(hellfire, 0.0);
    for yards in ["10", "9"] {
        let player = run_request(&edited(
            "demonology-warlock-sequence-change-target",
            &[(
                "\"distanceFromTarget\":25",
                &format!("\"distanceFromTarget\":{yards}"),
            )],
        ));
        let hellfire: f64 = casts_by_target(&player, 11684).iter().sum();
        assert!(hellfire > 0.0, "no Hellfire at {yards} yards");
    }
}

/// Vampiric Embrace against three targets, cast on the next target with the priest's damage
/// there: the debuff lands on that target and heals the priest from the damage it takes.
#[test]
fn vampiric_embrace_on_another_target_heals_the_priest() {
    let (_, player) = run("shadow-priest-vampiric-embrace-three-targets");
    let casts = casts_by_target(&player, 15286);
    assert!(casts.len() >= 2 && casts[1] > 0.0, "{casts:?}");
    assert!(resource_gain(&player, 15286, "ResourceTypeHealth") > 0.0);
}

/// The raid's Judgement of Light beside a Succubus: the demon's melee hits roll the heal's chance
/// as the player's do, and the demon, always at full health, gains nothing from it.
#[test]
fn judgement_of_light_runs_beside_a_melee_demon() {
    let (value, _) = run("demonology-warlock-succubus-judgement-of-light");
    assert!(kinds(&value).contains(&"judgement_of_light"));
    assert!(
        value["pets"]
            .as_array()
            .is_some_and(|pets| !pets.is_empty()),
        "the Succubus is simulated"
    );
}

/// A Manual Crowd Pummeler opener that swaps onto Dark Edge of Insanity with Iron Counterweight
/// (enchant 34): the enchant's speed aura multiplies melee speed by 1.03 while the swap wears it.
#[test]
fn a_swap_onto_a_speed_enchant_runs() {
    let (value, _) = run("enhancement-shaman-swap-speed-enchant");
    let speed = effects(&value, "speed_aura");
    assert!(
        speed.iter().any(
            |effect| effect["aura"] == "Enchant 34 Speed (ItemSlotMainHand)"
                && effect["melee_multiplier"] == 1.03
        ),
        "{speed:?}"
    );
}

/// A tanking Bear's Manual Crowd Pummeler opener swaps onto Headspike (+7 Defense): the target's
/// rolls under the swap's stat aura carry its Defense and the crit the bear takes.
#[test]
fn a_tanks_swap_that_changes_defense_runs() {
    let (value, _) = run("feral-bear-druid-swap-defense");
    assert!(value["enemy"]["rolls"].as_array().unwrap().len() > 1);
}

/// A Tauren Bear's Manual Crowd Pummeler opener with Hibernal Armor (a Droptimizer candidate):
/// Bear Form's health bonus on the swapped set is the reset's, give or take a rounding step the
/// runtime follows (1302 on the reset and 1301.999999999999 on the swap at 10 health a Stamina;
/// the same 1302 at Forever's 15 since 1 December 2026), so the request runs.
#[test]
fn a_bears_swap_that_rounds_the_health_bonus_runs() {
    let (value, _) = run("feral-bear-druid-swap-health-bonus");
    let bear = effects(&value, "bear_form");
    assert_eq!(bear.len(), 1);
    let reset = bear[0]["health_bonus"].as_f64().unwrap();
    let swap = effects(&value, "item_swap");
    let swapped = swap[0]["swapped"]
        .as_array()
        .unwrap()
        .iter()
        .find(|change| {
            change["path"]
                .as_str()
                .is_some_and(|path| path.ends_with("/health_bonus"))
        })
        .map_or(reset, |change| change["value"].as_f64().unwrap());
    assert!((reset - swapped).abs() < 1e-9, "{reset} against {swapped}");
}

/// A swapped set whose Bear Form health bonus really differs is still refused: the runtime keeps
/// the reset's bonus for the whole fight.
#[test]
fn a_bears_swap_that_changes_the_health_bonus_is_refused() {
    let mut value = prepared("feral-bear-druid-swap-health-bonus", Rules::Forever);
    let effects = value["effects"].as_array_mut().unwrap();
    let bear = effects
        .iter()
        .position(|effect| effect["kind"] == "bear_form")
        .unwrap();
    let path = format!("/effects/{bear}/health_bonus");
    let changed = effects[bear]["health_bonus"].as_f64().unwrap() + 10.0;
    let swap = effects
        .iter_mut()
        .find(|effect| effect["kind"] == "item_swap")
        .unwrap();
    let swapped = swap["swapped"].as_array_mut().unwrap();
    match swapped.iter_mut().find(|change| change["path"] == path) {
        Some(change) => change["value"] = json!(changed),
        None => swapped.push(json!({"path": path, "value": changed})),
    }
    let prepared: PreparedV2 = serde_json::from_value(value).unwrap();
    let refusal = format!("{:?}", check_prepared(&prepared).unwrap_err());
    assert!(refusal.contains("health_bonus"), "{refusal}");
}

/// Mark of the Champion against an Undead target: its 150 attack power against Undead and
/// Demons is the player's while the item is worn.
#[test]
fn mark_of_the_champion_against_undead_runs() {
    let (value, _) = run("dps-warrior-mark-of-the-champion-undead");
    let bonus = effects(&value, "mob_type_bonus");
    assert!(
        bonus
            .iter()
            .any(|effect| effect["aura"] == "Mark of the Champion (Physical)"
                && effect["ranged_attack_power"] == 150.0),
        "{bonus:?}"
    );
}

/// A Rogue moves to the next target once Rupture (11275) and Deadly Poison are up on the one it
/// is on: Rupture lands on all four targets, each with its own dot.
#[test]
fn a_rogue_keeps_rupture_on_several_targets() {
    let (_, player) = run("assassination-rogue-change-target-rupture");
    let ruptures = casts_by_target(&player, 11275);
    assert!(
        ruptures.len() >= 4 && ruptures[..4].iter().all(|&casts| casts > 0.0),
        "{ruptures:?}"
    );
    run("combat-rogue-change-target");
}

/// Chastise (1277335) in a Shadow Priest's rotation: Go casts it only at a Humanoid, which this
/// target is not, so it never casts.
#[test]
fn chastise_casts_only_at_a_humanoid() {
    let (_, player) = run("shadow-priest-chastise");
    assert_eq!(action(&player, 1277335, 0).0, 0.0);
}

/// Skysight (1259686), the Windshaper Skyborne racial, in a Hunter's rotation: the cast puts up
/// Elemental Blessing, which multiplies the movement speed while it lasts.
#[test]
fn skysight_casts_and_puts_up_its_blessing() {
    let (value, player) = run("hunter-skysight");
    assert!(effects(&value, "skysight")
        .iter()
        .any(|effect| effect["aura"] == "Elemental Blessing"));
    assert!(action(&player, 1259686, 0).0 > 0.0, "Skysight casts");
}

/// A Protection Paladin casts its own Devotion Aura (10293) while it is down: the cast turns the
/// aura on, once a fight, and its armor reaches the target's swings through the rolls.
#[test]
fn a_tanks_own_devotion_aura_casts() {
    let (value, player) = run("protection-paladin-devotion-aura");
    assert!(effects(&value, "paladin_aura_cast")
        .iter()
        .any(|effect| effect["ranks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|rank| rank["spell_id"] == 10293)));
    assert_eq!(action(&player, 10293, 0).0, 50.0);
}

#[test]
fn hammer_of_the_righteous_cleaves() {
    let (value, player) = run("protection-paladin-hammer-of-the-righteous");
    let effect = &effects(&value, "hammer_of_the_righteous")[0];
    assert_eq!(effect["spell_id"], 407632);
    assert_eq!(effect["weapon_dps"], 3.0);
    assert_eq!(effect["max_targets"], 4);
    let (casts, damage, _) = action(&player, 407632, 0);
    // 980 since push 113554's tree (978 before): the fixture's talents read in it. 961 since the
    // raid's Battle Shout VII, Strength of Earth V and Grace of Air III are the ranks below the
    // Ahn'Qiraj 20 books, which Forever's rules leave out. 971 since the 9 November live rows of
    // Plate of the Shaman King and Eye of Orgrimmar. 978 since Windfury Totem's Forever rules
    // (Holy Strike no longer rolls it, the triggering swing keeps its charges). 968 since
    // Judgement of Wisdom pays only on landed hits, which moved the rolls after a miss. 967 since
    // judgements are ranged attacks (hotfixes of 11 November 2026) and melee procs skip them.
    // 960 since Ironfoe's Fury of Forgewright rolls 3% under Forever's rules (13 November 2026).
    // 967 since every ability's main hand strike rolls Windfury Totem, Holy Strike and Hammer of
    // the Righteous among them (hotfixes of 13 November 2026). 949 since the totem's proc is a
    // weapon strike (Forever's rules of 15 November 2026). 948 since a spell has no least chance
    // to miss under Forever's rules (4 December 2026): an explosive's hit cap no longer leaves 1%.
    // 958 since seal damage rolls no weapon proc under Forever's rules (5 December 2026). 959
    // since an elixir's Intellect does not stack with Arcane Brilliance (12 December 2026). 942
    // since seal damage rolls weapon procs again (21 December 2026): Ironfoe and Fiery Weapon.
    assert_eq!(casts, 942.0);
    assert!(damage > 0.0);
}

#[test]
fn seal_of_wisdom_restores_mana_beside_the_raids_judgement() {
    let (value, player) = run("retribution-paladin-seal-of-wisdom");
    assert!(!effects(&value, "seal_of_wisdom").is_empty());
    assert!(resource_gain(&player, 20168, "ResourceTypeMana") > 0.0);
    // Go's JowManaMetrics: both judgements restore under the action of the first to restore.
    let own = resource_gain(&player, 20186, "ResourceTypeMana");
    let raid = resource_gain(&player, 20355, "ResourceTypeMana");
    assert!(own + raid > 0.0);
    assert!(own == 0.0 || raid == 0.0, "own {own} raid {raid}");
}

#[test]
fn seal_of_justice_judges_justice() {
    let (value, player) = run("retribution-paladin-seal-of-justice");
    assert!(!effects(&value, "seal_of_justice").is_empty());
    // 3298 since push 113554's tree (3983 before): the fixture's talents read in it. 3295 since
    // Windfury Totem's Forever rules. 3262 since Judgement of Wisdom pays only on landed hits.
    // 3258 since the 11 November live rows of Truestrike Shoulders and Battleborn Armbraces.
    // 3256 since judgements are ranged attacks (hotfixes of 11 November 2026). 3273 since every
    // ability's main hand strike rolls Windfury Totem (hotfixes of 13 November 2026). 3282 since
    // the totem's proc is a weapon strike (15 November 2026). 3269 since a spell has no least
    // chance to miss under Forever's rules (4 December 2026), so the fixture's sapper charges,
    // at the hit cap, never miss. 3273 since every class regenerates a quarter of its Spirit a
    // second up to 50 Spirit and 6.25 and an eighth above (Forever rules, 5 December 2026). 3159
    // since the fixture's Elixir of Cunning adds no Intellect beside Arcane Brilliance (Forever
    // rules, 12 December 2026): less mana, fewer seals.
    assert_eq!(action(&player, 20164, 0).0, 3159.0);
    // 756 since the 9 November live rows of Bloodmail Gauntlets, Bloodmail Boots and Songstone of
    // Ironforge (754 before). 759 since Windfury Totem's Forever rules. 751 since Judgement of
    // Wisdom pays only on landed hits. 748 since the 11 November live rows of Truestrike
    // Shoulders and Battleborn Armbraces. 749 since judgements are ranged attacks (hotfixes of
    // 11 November 2026). 754 since every ability's main hand strike rolls Windfury Totem
    // (hotfixes of 13 November 2026). 748 since the totem's proc is a weapon strike (15
    // November 2026). 752 since a spell has no least chance to miss (4 December 2026). 739 since
    // the Elixir of Cunning adds no Intellect beside Arcane Brilliance (12 December 2026).
    assert_eq!(action(&player, 20184, 0).0, 739.0);
}

/// Shield Bash, Mocking Blow, Disarm, Intercept, Revenge off the target's threat and Freezing
/// Trap, each first in its rotation: the casts each makes in 50 fights.
#[test]
fn warrior_strikes_and_freezing_trap_run() {
    for (name, spell_id, casts) in [
        // 530 since Windfury Totem's and Sword Specialization's Forever rules (531 before). 531
        // since rage from damage taken reads the attacker's level and Shield Bash strikes with
        // the main hand (12 November 2026). 530 since weapon procs do not hear Shield Slam or
        // Shield Bash (13 November 2026). 529 since Ironfoe's Fury of Forgewright rolls 3%. 531
        // since every ability's main hand strike rolls Windfury Totem, the shield strikes too
        // (hotfixes of 13 November 2026). 530 since Shield Slam and Shield Bash no longer roll
        // it (hotfixes of 16 November 2026).
        ("protection-warrior-shield-bash", 1672, 530.0),
        // 78 since the notes of 2 November (Two-Handed Weapon Specialization 6%, Slam on 15 sec)
        // changed the rage a fight has (77 after #183 and #184).
        // 77 since the 11 November live rows of Truestrike Shoulders and Battleborn Armbraces.
        // 78 since Windfury Totem's proc is a weapon strike (15 November 2026). 79 since a
        // warrior's Sunder Armor is cast under the raid's Expose Armor (5 December 2026).
        ("arms-warrior-mocking-blow", 20560, 79.0),
        ("protection-warrior-disarm", 676, 129.0),
        ("warrior-intercept", 20617, 50.0),
        ("arms-warrior-revenge", 25288, 0.0),
        // Hotfix push 113554 puts Freezing Trap on Explosive Trap's cooldown (category 411).
        // 212 since the Aimed Shot precast at -1.75 s, which haste finished at -0.01 s, finishes
        // on the pull (docs/prepull-damage.md); 213 before. 215 since the Cat swings at its
        // owner's melee and attack speed (Rapid Fire), which moves the fights' random draws. 211
        // since Judgement of Wisdom pays only on landed hits. 212 since the 11 November live row
        // of Truestrike Shoulders. 213 since Windfury Totem's proc is a weapon strike (15
        // November 2026). 214 since the Aimed Shot precast leaves its travel time before the
        // pull and lands on it (25 November 2026). 212 since Forever's Spirit regeneration for
        // every class (5 December 2026). 207 since a melee swing restarts the Auto Shot timer,
        // as the live game does (7 December 2026). 208 since an elixir's Intellect does not
        // stack with Arcane Brilliance (12 December 2026).
        ("hunter-freezing-trap", 1499, 208.0),
    ] {
        let (_, player) = run(name);
        assert_eq!(action(&player, spell_id, 0).0, casts, "{name}");
    }
}

/// Thorns (9910): the cast turns on the druid's own shield, which strikes the target a spell
/// batch window after each swing a tank takes, for its fixed amount.
#[test]
fn a_druids_own_thorns_strikes_back() {
    let (value, player) = run("feral-bear-druid-thorns");
    assert_eq!(
        effects(&value, "druid_thorns")[0]["aura"],
        "Thorns (Player)"
    );
    let shield = effects(&value, "spell_data_damage_proc")
        .into_iter()
        .find(|effect| effect["trigger_aura"] == "Thorns (Player)")
        .expect("the tank's own Thorns strikes back");
    // core.NewDamageShield's fixed amount, which draws nothing.
    assert!(shield["roll"].is_null());
    // 991 with the raid's Battle Shout VII, Strength of Earth V and Grace of Air III at the
    // ranks below their Ahn'Qiraj 20 books (993 before). 993 again since the 9 November live row
    // of Tarnished Elven Ring (10 Agility, was 15), which the bear wears twice. 995 since the
    // 11 November live rows of Truestrike Shoulders and Blackmist Armguards. 998 since Windfury
    // Totem's proc is a weapon strike (15 November 2026). 1027 since Forever's Spirit
    // regeneration for every class (5 December 2026). 1023 since the Druid tuning of 4 December
    // (hotfix push 114696), which moves the bear's fights.
    assert_eq!(action(&player, 9910, 0).0, 1023.0);
    assert!(action(&player, 9910, 2).1 > 0.0);
    // Off the target's threat nothing hits the druid, so the shield never strikes.
    let (_, player) = run("balance-druid-thorns");
    // 1634 since a missed Wrath banks no Eclipse charges (1631 before, with the rotation's
    // Starfire VII, 25298, an Ahn'Qiraj 20 book, read as Starfire VI; 1634 before that). 1680
    // since the 9 November live rows of Crimson Felt Hat, Star of Mystaria, Waterspout Boots and
    // Songstone of Ironforge. 1659 since Judgement of Wisdom pays only on landed hits, which
    // moved the rolls after a missed spell. 1647 since the 11 November live rows of Ban'thok Sash,
    // Hands of Power, Robe of Everlasting Night and Burial Shawl, and Star of Mystaria's hit
    // counted once (1.3%, not 1.3% and 1% spell hit). 1651 since Blessed Band of Light gives no
    // hit (hotfixes of 13 November 2026), which moved the rolls after a missed spell. 1655 since
    // the 25 November Balance changes (Starlight Wrath's faster Starfire, Eclipse's Wrath crit).
    // 1742 since Forever's Spirit regeneration for every class (5 December 2026). 1672 since
    // the fixture's elixir adds no Intellect beside Arcane Brilliance (12 December 2026).
    assert_eq!(action(&player, 9910, 0).0, 1672.0);
    assert_eq!(action(&player, 9910, 2).1, 0.0);
}

/// A Shockadin's Manual Crowd Pummeler opener onto Blade of Hanna. Push 113554 removes One-Handed
/// Weapon Specialization, which the swap used to carry, so the fixture's talents read in its tree
/// carry no mod. With Two-Handed Weapon Specialization 3/3 the swap carries its damage and, since
/// push 113554, its -20% threat (effect 1367246): on under both two-handers.
#[test]
fn a_swap_carries_the_weapon_specializations() {
    let name = "shockadin-paladin-mcp-swap-one-hand-specialization";
    let spell_mods = |value: &Value| -> Vec<Value> {
        effects(value, "item_swap")[0]["callbacks"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|callback| callback["kind"] == "spell_mod")
            .cloned()
            .collect()
    };
    let (forever, _) = run(name);
    assert!(spell_mods(&forever).is_empty());

    let mut request = request(name);
    // The fixture's talents in push 113554's tree, with Two-Handed Weapon Specialization 3/3.
    request["raid"]["parties"][0]["players"][0]["talentsString"] =
        Value::from("20123210002001-553220020100005-500000000003");
    let value = prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|error| panic!("{name}: {error:?}"));
    let mods = spell_mods(&value);
    let kinds: Vec<(&str, f64)> = mods
        .iter()
        .map(|callback| {
            (
                callback["mod"]["kind"].as_str().unwrap(),
                callback["mod"]["value"].as_f64().unwrap(),
            )
        })
        .collect();
    // Physical damage, then Holy damage (the notes of 2 November 2026 raise both), then threat.
    assert_eq!(
        kinds,
        [
            ("damage_done_pct", 0.06),
            ("damage_done_pct", 0.06),
            ("threat_multiplier_pct", -0.2)
        ],
        "{mods:?}"
    );
    for callback in &mods {
        assert_eq!(
            (&callback["main"], &callback["swapped"]),
            (&Value::Bool(true), &Value::Bool(true))
        );
    }
}

/// A Manual Crowd Pummeler opener that swaps back to Ironfoe (11684): Fury of Forgewright is off
/// while the Pummeler is in the hand and on once Ironfoe is.
#[test]
fn a_swap_back_to_ironfoe_runs() {
    let (value, _) = run("retribution-paladin-swap-ironfoe");
    let swap = effects(&value, "item_swap");
    let fury: Vec<&Value> = swap[0]["callbacks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|callback| callback["aura"] == "Fury of Forgewright")
        .collect();
    assert_eq!(fury.len(), 1, "{fury:?}");
    assert_eq!(
        (&fury[0]["main"], &fury[0]["swapped"]),
        (&json!("off"), &json!("on"))
    );
}

/// The uptime of the player's aura with this spell id, summed over its tags.
fn aura_uptime(player: &Value, spell_id: i64) -> f64 {
    player["auras"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|aura| aura["id"]["spellId"].as_i64() == Some(spell_id))
        .map(|aura| aura["uptimeSecondsAvg"].as_f64().unwrap_or(0.0))
        .sum()
}

/// Runs a prepared input through the gate.
fn run_prepared(value: &Value) -> Value {
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|error| panic!("{error:?}"));
    simulate_prepared(&prepared).unwrap().result
}

/// Beaststalker Armor (5) on an Enhancement Shaman (production sim 672e9c16, 2 November 2026):
/// Forever does not lock Dungeon Set 1 to its class, and the five piece bonus's 5% chance on
/// landed melee and ranged autoattacks restores 200 mana (450577) to any wearer with a mana bar.
/// The Hunter domain exports it for a Hunter; the gate refused it on anyone else.
#[test]
fn beaststalker_armor_restores_a_shamans_mana() {
    let (value, player) = run("enhancement-shaman-beaststalker-armor");
    let procs = effects(&value, "mana_proc");
    assert_eq!(procs.len(), 1, "{procs:?}");
    assert_eq!(procs[0]["trigger_aura"], "Beaststalker Armor 5P");
    assert_eq!(
        (&procs[0]["mana"], &procs[0]["delay_ns"]),
        (&json!(200.0), &json!(10_000_000))
    );
    assert!(effects(&value, "hunter_set_mana_proc").is_empty());
    let gain = resource_gain(&player, 450577, "ResourceTypeMana");
    assert!(gain > 0.0, "{gain}");
    // The Go reference has no such effect, so its rules still refuse it.
    let reference: PreparedV2 = serde_json::from_value(prepared(
        "enhancement-shaman-beaststalker-armor",
        Rules::GoReference,
    ))
    .unwrap();
    assert!(check_prepared(&reference).is_err());
}

/// A Manual Crowd Pummeler opener that swaps onto the shaman's own weapon beside Badge of the
/// Swarmguard (production sims 472a5d95, 599bddd8 and 2a8fbade, 1 November 2026): the badge's
/// proc manager rolls a rate for the main hand's speed, which the swap rebuilds. With the
/// Pummeler's chances zeroed, the badge stacks in a five minute fight only through its second
/// use, after the swap, at the swapped weapon's chances.
#[test]
fn a_swap_rebuilds_the_swarmguards_chances() {
    let (value, _) = run("enhancement-shaman-swap-swarmguard");
    let badge = effects(&value, "stacking_cd_on_use")
        .into_iter()
        .position(|effect| effect["item_id"] == 21670)
        .unwrap();
    let mut value = edited(
        "enhancement-shaman-swap-swarmguard",
        &[(r#""duration":60"#, r#""duration":300"#)],
    );
    shaman_layout::forever_request(&mut value);
    value = prepare_json_with(value.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    let index = value["effects"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .filter(|(_, effect)| effect["kind"] == "stacking_cd_on_use")
        .nth(badge)
        .unwrap()
        .0;
    let swapped = effects(&value, "item_swap")[0]["swapped"].clone();
    assert!(swapped
        .as_array()
        .unwrap()
        .iter()
        .any(|change| change["path"]
            .as_str()
            .unwrap()
            .starts_with(&format!("/effects/{index}/chances"))));
    let player = |result: &Value| result["raidMetrics"]["parties"][0]["players"][0].clone();
    let followed = player(&run_prepared(&value));
    for chance in value["effects"][index]["chances"].as_array_mut().unwrap() {
        chance["chance"] = json!(0.0);
    }
    let after_swap = player(&run_prepared(&value));
    let stacks = |player: &Value| aura_uptime(player, 26481);
    // The badge still stacks with the Pummeler's chances zeroed, which needs the swapped
    // weapon's chances. Zeroing the first use's chances moves the uptime by less than the noise
    // between the two runs, so the two uptimes are not compared.
    assert!(stacks(&followed) > 0.0, "{}", stacks(&followed));
    assert!(stacks(&after_swap) > 0.0);
}

/// A Retribution Paladin's Manual Crowd Pummeler opener that swaps onto Dark Iron Sunderer
/// (production sims 00ee2f2b and c468fd40, 1 November 2026): the Sunderer's Cleave Armor has no
/// chances while the Pummeler is in the hand, and the swap's proc manager gives it its own.
#[test]
fn a_swap_onto_dark_iron_sunderer_cleaves_armor() {
    let (value, _) = run("retribution-paladin-swap-dark-iron-sunderer");
    let procs = effects(&value, "armor_debuff_proc");
    let sunderer = procs
        .iter()
        .find(|effect| effect["trigger_aura"] == "Dark Iron Sunderer")
        .unwrap();
    assert_eq!(sunderer["chances"], json!([]));
    let result = run_prepared(&value);
    let target = &result["encounterMetrics"]["targets"][0];
    let cleaved: f64 = target["auras"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|aura| aura["id"]["spellId"] == 15280)
        .map(|aura| aura["uptimeSecondsAvg"].as_f64().unwrap_or(0.0))
        .sum();
    assert!(cleaved > 0.0, "{target}");
}

/// A Combat Rogue's strict sequence that casts Vanish, Adrenaline Rush and Blade Flurry at the
/// player (production sims 519a3701 and 15fb0511, 1 November 2026): they act on the rogue alone,
/// so the casts run as at the target. The recorded sequence opens with Stealth, which never casts
/// in combat, so the test's own sequence leaves it out.
#[test]
fn a_rogues_own_cooldowns_cast_at_the_player() {
    run("combat-rogue-self-casts-at-player");
    let mut value = request("combat-rogue-self-casts-at-player");
    let at_player = |spell: i64| json!({"castSpell": {"spellId": {"spellId": spell}, "target": {"type": "Player"}}});
    value["raid"]["parties"][0]["players"][0]["rotation"]["priorityList"][0] = json!({
        "action": {"strictSequence": {"actions": [at_player(1856), at_player(13750), at_player(13877)]}}
    });
    let player = run_request(&value);
    for spell in [1856, 13750, 13877] {
        assert!(action(&player, spell, 0).0 >= 50.0, "spell {spell}");
    }
}

/// A Rogue's Slice and Dice and Blade Flurry cast at the player, before the pull and in the
/// priority list (production sims 196452d6 and e91ebfae, 8 December 2026, a Subtlety Rogue
/// refused over "prepull action 2: castSpell of spell 6774 at a unit other than the first
/// target"): both act on the rogue alone, so naming the rogue changes nothing. The fight is the
/// same one, cast for cast and to the same damage, as with no unit named.
#[test]
fn a_rogues_own_spells_cast_at_the_player_before_the_pull() {
    let rotation = |target: Option<Value>| {
        let cast = |spell: i64| {
            let mut cast = json!({"spellId": {"spellId": spell}});
            if let Some(target) = &target {
                cast["target"] = target.clone();
            }
            json!({ "castSpell": cast })
        };
        let mut value = request("combat-rogue-self-casts-at-player");
        let rotation = &mut value["raid"]["parties"][0]["players"][0]["rotation"];
        rotation["prepullActions"] = json!([
            {"action": cast(13877), "doAtValue": {"const": {"val": "-2s"}}},
            {"action": cast(6774), "doAtValue": {"const": {"val": "-1s"}}},
        ]);
        let mut slice = cast(6774);
        slice["condition"] = json!({"cmp": {"op": "OpLt",
            "lhs": {"auraRemainingTime": {"auraId": {"spellId": 6774}}},
            "rhs": {"const": {"val": "3s"}}}});
        rotation["priorityList"][0] = json!({ "action": slice });
        run_request(&value)
    };
    // A finisher's casts are split by the combo points spent, one tag for each count.
    let casts = |player: &Value, spell: i64| -> f64 {
        player["actions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|action| action["id"]["spellId"].as_i64() == Some(spell))
            .flat_map(|action| action["targets"].as_array().unwrap())
            .map(|target| target["casts"].as_f64().unwrap_or(0.0))
            .sum()
    };
    let unnamed = rotation(None);
    assert!(casts(&unnamed, 6774) >= 50.0);
    assert!(casts(&unnamed, 13877) >= 50.0);
    for target in [json!({"type": "Self"}), json!({"type": "Player"})] {
        let named = rotation(Some(target.clone()));
        // The casts are booked on the unit named, and nothing else moves.
        for spell in [6774, 13877] {
            assert_eq!(
                casts(&named, spell),
                casts(&unnamed, spell),
                "{spell} at {target}"
            );
        }
        assert_eq!(named["dps"]["avg"], unnamed["dps"]["avg"], "{target}");
    }
}

/// The stat aura combination with only `label` up, and the one with no aura up.
fn alone_and_base<'a>(prepared: &'a Value, label: &str) -> (usize, &'a Value, &'a Value) {
    let stat_auras = effects(prepared, "stat_auras");
    assert_eq!(stat_auras.len(), 1);
    let auras = stat_auras[0]["auras"].as_array().unwrap();
    let bit = auras
        .iter()
        .position(|aura| aura == label)
        .unwrap_or_else(|| panic!("{label} is no stat aura: {auras:?}"));
    let combos = &stat_auras[0]["combos"];
    (bit, &combos[1 << bit], &combos[0])
}

/// Quel'Serrar on a Protection Paladin tank (production sims 0f6efd63, 338079ed, eadd22f1 and
/// 1524d32a, 1 November 2026): its Sanctuary (22850) grants 13 Defense, 300 Armor and 30 Attack
/// Power, and its Defense and Armor change the target's swings, which the gate refused. The buff
/// is now a stat aura, so the swing rolls are read with it up: 13 Defense moves the miss, dodge,
/// parry and block chances up and the crit chance down by 0.52% each, and the Armor lowers the
/// armor multiplier.
#[test]
fn quel_serrars_sanctuary_changes_the_targets_swings() {
    let (value, player) = run("protection-paladin-quel-serrar");
    let (bit, alone, base) = alone_and_base(&value, "Quel'Serrar Proc");
    let power = |combo: &Value| combo["AttackPower"].as_f64().unwrap();
    assert_eq!(power(alone) - power(base), 30.0);
    let rolls = value["enemy"]["rolls"].as_array().unwrap();
    let (up, down) = (&rolls[1 << bit], &rolls[0]);
    for (step, sign) in [
        ("miss_chance", 1.0),
        ("dodge_chance", 1.0),
        ("parry_chance", 1.0),
        ("block_chance", 1.0),
        ("crit_chance", -1.0),
    ] {
        let moved = up[step].as_f64().unwrap() - down[step].as_f64().unwrap();
        assert!((moved - sign * 0.0052).abs() < 1e-9, "{step} moved {moved}");
    }
    assert!(up["armor_multiplier"].as_f64().unwrap() < down["armor_multiplier"].as_f64().unwrap());
    assert!(aura_uptime(&player, 22850) > 0.0);
}

/// Destiny (647) on a Warrior who does not tank: the chance on hit's buff (17152, Strength 200)
/// was activated but read as no stat aura, so its Strength never reached the runtime. It is now
/// one, as Quel'Serrar's is, without the Defense, which only the target's swings at a tank read.
#[test]
fn destinys_strength_reaches_the_runtime() {
    let value = edited(
        "dps-warrior-mark-of-the-champion-undead",
        &[(r#""id":235480"#, r#""id":647"#)],
    );
    let prepared = prepare_json_with(value.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    let (_, alone, base) = alone_and_base(&prepared, "Destiny Proc");
    assert!(
        alone["AttackPower"].as_f64().unwrap() > base["AttackPower"].as_f64().unwrap(),
        "{alone} {base}"
    );
    let player = run_prepared(&prepared)["raidMetrics"]["parties"][0]["players"][0].clone();
    assert!(aura_uptime(&player, 17152) > 0.0);
}

/// The Black Book on a Demonology Warlock with the Imp out (production sim f0aad096, 1 November
/// 2026): its use had no exported effect. Under Forever's rules its Blessing (23720) doubles the
/// demon's damage done in every school for 30 sec, on a 5 minute cooldown (client 70707), so a
/// two minute fight casts it once and the Imp's Firebolt deals more than without the book.
#[test]
fn the_black_book_doubles_the_demons_damage() {
    let (value, player) = run("demonology-warlock-black-book");
    let book = effects(&value, "black_book");
    assert_eq!(book.len(), 1, "{book:?}");
    assert_eq!(book[0]["aura"], "Blessing of the Black Book");
    assert_eq!(book[0]["damage_multiplier"], json!(2.0));
    let uses: f64 = player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"]["itemId"] == 19337)
        .flat_map(|action| action["targets"].as_array().unwrap())
        .map(|target| target["casts"].as_f64().unwrap_or(0.0))
        .sum();
    assert_eq!(uses, 50.0, "one use in each of the 50 iterations");
    let without = run_request(&edited(
        "demonology-warlock-black-book",
        &[(r#"{"id":19337}"#, "{}")],
    ));
    let firebolt = |player: &Value| {
        player["pets"][0]["actions"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|action| action["targets"].as_array().unwrap())
            .map(|target| target["damage"].as_f64().unwrap_or(0.0))
            .sum::<f64>()
    };
    assert!(
        firebolt(&player) > 1.15 * firebolt(&without),
        "{} {}",
        firebolt(&player),
        firebolt(&without)
    );
    // The reference's Classic Black Book has no such effect, so its rules still refuse it.
    let reference = request("demonology-warlock-black-book").to_string();
    let refused = prepare_json_with(reference.as_bytes(), "rust", Rules::GoReference).unwrap_err();
    assert!(
        format!("{refused:?}").contains("major cooldown item 19337 has no exported effect"),
        "{refused:?}"
    );
}

/// Quel'Serrar on a Warrior who does not tank and throws Goblin Sapper Charges, against
/// Dragonkin: the Sanctuary's 13 Defense lowers the crit the sapper's hit on its thrower takes by
/// 0.52%, which the stat aura combinations carry, and its 36 melee attack power against Dragonkin
/// (22850, aura 102 of mask 2) holds while it is up. Against Undead the bonus is not exported.
#[test]
fn quel_serrar_off_a_tank_against_dragonkin() {
    let quel_serrar = (r#""id":235480"#, r#""id":18348"#);
    let dragonkin = (
        r#""mobType":"MobTypeUndead""#,
        r#""mobType":"MobTypeDragonkin""#,
    );
    let value = edited(
        "dps-warrior-mark-of-the-champion-undead",
        &[quel_serrar, dragonkin],
    );
    let prepared = prepare_json_with(value.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    assert_eq!(effects(&prepared, "goblin_sapper").len(), 1);
    let (_, alone, base) = alone_and_base(&prepared, "Quel'Serrar Proc");
    let taken = |combo: &Value| combo["PseudoReducedCritTakenPercent"].as_f64().unwrap();
    assert!(
        (taken(alone) - taken(base) - 0.0052).abs() < 1e-12,
        "{alone} {base}"
    );
    let bonuses = effects(&prepared, "mob_type_bonus");
    let bonus = bonuses
        .iter()
        .find(|effect| effect["aura"] == "Quel'Serrar Proc")
        .unwrap_or_else(|| panic!("{bonuses:?}"));
    assert_eq!(bonus["melee_attack_power"], json!(36.0));
    assert_eq!(bonus["ranged_attack_power"], json!(0.0));
    run_prepared(&prepared);
    let undead = edited("dps-warrior-mark-of-the-champion-undead", &[quel_serrar]);
    let undead = prepare_json_with(undead.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    assert!(effects(&undead, "mob_type_bonus")
        .iter()
        .all(|effect| effect["aura"] != "Quel'Serrar Proc"));
}

/// An Orc Enhancement Shaman with Jom Gabbar (production sim ff415e0d, 1 November 2026): the
/// totems, the swap, the imbues and the potion take 10 stat aura bits, Blood Fury one and Jom
/// Gabbar's stacks four, 15 in all, past the reference's 14. Forever's rules combine up to 16.
#[test]
fn fifteen_stat_aura_bits_run() {
    let (value, _) = run("enhancement-shaman-fifteen-stat-aura-bits");
    let stat_auras = effects(&value, "stat_auras");
    let auras = stat_auras[0]["auras"].as_array().unwrap();
    for label in ["Blood Fury", "Jom Gabbar"] {
        assert!(auras.contains(&json!(label)), "{auras:?}");
    }
    assert_eq!(stat_auras[0]["combos"].as_array().unwrap().len(), 1 << 15);
    let reference = request("enhancement-shaman-fifteen-stat-aura-bits").to_string();
    let refused = prepare_json_with(reference.as_bytes(), "rust", Rules::GoReference).unwrap_err();
    assert!(
        format!("{refused:?}").contains("exceed the combination limit"),
        "{refused:?}"
    );
}

/// A Feral Bear Druid with Insect Swarm talented whose rotation never casts it (production sims
/// 6558f1f1 and 33db8dfb, 2 November 2026): the debuff that lowers the target's chance to hit
/// can never go up, so the target's swings stay as the reset has them. A rotation that casts
/// Insect Swarm is still refused, since the runtime does not follow the debuff's change.
#[test]
fn an_uncast_insect_swarm_leaves_a_bears_target_alone() {
    let (value, _) = run("feral-bear-druid-insect-swarm-unused");
    assert!(kinds(&value).contains(&"insect_swarm"));
    let cast = edited(
        "feral-bear-druid-insect-swarm-unused",
        &[(
            r#""priorityList":["#,
            r#""priorityList":[{"action":{"castSpell":{"spellId":{"spellId":24977}}}},"#,
        )],
    );
    let prepared = prepare_json_with(cast.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    let prepared: PreparedV2 = serde_json::from_value(prepared).unwrap();
    let refused = check_prepared(&prepared).unwrap_err();
    assert!(
        format!("{refused:?}").contains("Insect Swarm (Player) changes the target's swings"),
        "{refused:?}"
    );
}

/// A Feral Druid in Shadowcraft Armor (5) swapping onto the Manual Crowd Pummeler (production
/// sim 695f1488, 2 November 2026): the set's energize rolls through a legacy PPM manager, which
/// an item swap rebuilds for the weapons in the hands, as Lightforge Armor's.
#[test]
fn shadowcraft_armor_energizes_beside_a_swap() {
    let (value, player) = run("feral-druid-swap-shadowcraft-armor");
    assert!(kinds(&value).contains(&"item_swap"));
    assert!(kinds(&value).contains(&"energize_proc"));
    assert!(resource_gain(&player, 27787, "ResourceTypeEnergy") > 0.0);
}

/// Recklessness on an execute phase check without a threshold (production sim 484ad888,
/// 2 November 2026): Go builds no value for the unset threshold, so the action has no
/// condition, exactly as the same request without it.
#[test]
fn an_execute_phase_without_a_threshold_drops_out() {
    let (_, player) = run("dps-warrior-execute-phase-unset");
    assert!(action(&player, 1719, 0).0 > 0.0, "Recklessness casts");
    let without = run_request(&edited(
        "dps-warrior-execute-phase-unset",
        &[(r#","condition":{"isExecutePhase":{}}"#, "")],
    ));
    assert_eq!(player["dps"], without["dps"]);
}

/// A Demonology Warlock reading its target's health percent (production sim e375ed8a,
/// 2 November 2026): Go enables health bars only on the raid's characters and pets, so the
/// value builds nothing and drops out of its `and`, exactly as the same request without it.
#[test]
fn a_targets_health_percent_drops_out() {
    let (_, player) = run("demonology-warlock-target-health-percent");
    let without = run_request(&edited(
        "demonology-warlock-target-health-percent",
        &[(
            r#"{"cmp":{"lhs":{"currentHealthPercent":{"sourceUnit":{"type":"CurrentTarget"}}},"op":"OpLt","rhs":{"const":{"val":"35%"}}}},"#,
            "",
        )],
    ));
    assert_eq!(player["dps"], without["dps"]);
}

/// A Retribution Paladin's own rotation built around the Manual Crowd Pummeler (9449), run with
/// the Pummeler taken off (production sims 3106cb7e and fb6fb3a0, 4 November 2026). The Haste
/// aura (13494) is then unknown, so an action that needs it up folds to false and Go prunes it.
/// One action asks for it or an execute phase with a swing time check, and preparation could not
/// tell whether that `or` folds to false, so it refused the rotation. Go builds the swing values
/// and the execute phase check whatever the gear: the `or` reads as the check.
#[test]
fn a_rotation_for_a_removed_crowd_pummeler_prepares() {
    let name = "retribution-paladin-swap-without-crowd-pummeler";
    let (_, player) = run(name);
    assert!(action(&player, 20920, 0).0 > 0.0, "Seal of Command casts");
    // The Go reference, on the Go tree, equals the Go engine at the pin to the last digit.
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("fixtures/forever-gaps/{name}.request.json"));
    let recorded = String::from_utf8(fs::read(path).unwrap()).unwrap();
    let go_tree = recorded.replace(
        r#""talentsString":"050050002-503-05233301001301351""#,
        r#""talentsString":"52003-503-05225231001330321""#,
    );
    assert_ne!(recorded, go_tree);
    let reference = prepare_json_with(go_tree.as_bytes(), "rust", Rules::GoReference).unwrap();
    let reference: PreparedV2 = serde_json::from_value(reference).unwrap();
    check_prepared(&reference).unwrap();
    let result = simulate_prepared(&reference).unwrap().result;
    let player = &result["raidMetrics"]["parties"][0]["players"][0];
    assert_eq!(player["dps"]["avg"].as_f64(), Some(735.1341492796465));
}

/// The player's damage on each target of an action with this spell id and tag, in unit order.
fn damage_by_target(player: &Value, spell_id: i64, tag: i64) -> Vec<f64> {
    let action = player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|action| {
            action["id"]["spellId"].as_i64() == Some(spell_id)
                && action["id"]["tag"].as_i64().unwrap_or(0) == tag
        })
        .unwrap_or_else(|| panic!("no action {spell_id} tag {tag}"));
    action["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|target| target["damage"].as_f64().unwrap_or(0.0))
        .collect()
}

/// The uptime of an aura with this spell id and no tag on each target of the encounter.
fn target_uptimes(result: &Value, spell_id: i64) -> Vec<f64> {
    result["encounterMetrics"]["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|target| {
            target["auras"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|aura| {
                    aura["id"]["spellId"].as_i64() == Some(spell_id)
                        && aura["id"]["tag"].as_i64().unwrap_or(0) == 0
                })
                .map(|aura| aura["uptimeSecondsAvg"].as_f64().unwrap_or(0.0))
                .sum()
        })
        .collect()
}

/// A recorded request as the file holds it.
fn recorded(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("fixtures/forever-gaps/{name}.request.json"));
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

/// A request prepared under Go's rules, through the gate and run: the result.
fn run_go_rules(request: &Value) -> Value {
    let value =
        prepare_json_with(request.to_string().as_bytes(), "rust", Rules::GoReference).unwrap();
    run_prepared(&value)
}

/// The player's metrics of a result.
fn first_player(result: &Value) -> &Value {
    &result["raidMetrics"]["parties"][0]["players"][0]
}

/// A Protection Paladin who tabs between three targets every 1.5 seconds and casts at each
/// (production sims a24b088f, c2f83691, c4f312be, ee6188ba, fa5e3460 and 4f3f0444, 3 November
/// 2026). Each cast lands on the target the paladin faces: Holy Strike (10333) and Hammer of
/// Wrath (24239) hit all three, and the seal's procs and judgements follow.
#[test]
fn a_paladin_casts_at_the_target_it_changes_to() {
    let (_, player) = run("protection-paladin-change-target-casts");
    for (spell, tag) in [(10333, 0), (24239, 0), (20286, 0)] {
        let damage = damage_by_target(&player, spell, tag);
        assert!(
            damage[..3].iter().all(|&dealt| dealt > 0.0),
            "{spell}: {damage:?}"
        );
    }
}

/// The same change of target pattern on a Retribution and Protection Paladin of the reference's
/// tree (the five target tanking reference with the production sims' changes of target first):
/// under Go's rules it matches the pinned Go engine to the last digit, Vindication (440667) and
/// the judgement refresh on each target included. With Seal of the Crusader in place of Seal of
/// Righteousness and without the raid's Judgement of the Crusader, the judgement's debuff
/// (20300) goes up on the targets it is cast at, as in Go. Go a667dce84, `GOMAXPROCS=1`, 50
/// iterations, seed 42.
#[test]
fn a_paladins_casts_at_other_targets_match_go() {
    let name = "ret-protection-paladin-change-target-casts-go-tree";
    let result = run_go_rules(&recorded(name));
    let player = first_player(&result);
    assert_eq!(player["dps"]["avg"].as_f64(), Some(684.6135919298804));
    assert_eq!(player["threat"]["avg"].as_f64(), Some(1147.1546283790585));
    let vindication = target_uptimes(&result, 440667);
    assert!(
        vindication[1] > 0.0 && vindication[2] > 0.0,
        "{vindication:?}"
    );

    let text = recorded(name)
        .to_string()
        .replace(r#""spellId":20293"#, r#""spellId":20305"#);
    let mut crusader: Value = serde_json::from_str(&text).unwrap();
    crusader["raid"]["debuffs"]
        .as_object_mut()
        .unwrap()
        .remove("judgementOfTheCrusader");
    let result = run_go_rules(&crusader);
    let player = first_player(&result);
    assert_eq!(player["dps"]["avg"].as_f64(), Some(535.97876169079));
    assert_eq!(player["threat"]["avg"].as_f64(), Some(851.9503957344222));
    let judged = target_uptimes(&result, 20300);
    assert!(judged[1] > 0.0 && judged[2] > 0.0, "{judged:?}");
}

/// Faerie Fire at another target puts up that target's copy of the debuff, as Go's
/// `FaerieFireAuras` by unit index: a Balance Druid of the Thorns fixture against three targets,
/// without the raid's Faerie Fire, keeps it on the second target only.
#[test]
fn faerie_fire_lands_on_the_target_it_is_cast_at() {
    let mut request = request("balance-druid-thorns");
    let target = request["encounter"]["targets"][0].clone();
    request["encounter"]["targets"] = Value::from(vec![target.clone(), target.clone(), target]);
    request["raid"]["debuffs"]
        .as_object_mut()
        .unwrap()
        .remove("faerieFire");
    let second = json!({"type": "Target", "index": 1});
    let line = json!({"action": {
        "castSpell": {"spellId": {"spellId": 9907}, "target": second},
        "condition": {"not": {"val": {"auraIsActive": {"auraId": {"spellId": 9907}, "sourceUnit": second}}}}
    }});
    request["raid"]["parties"][0]["players"][0]["rotation"]["priorityList"]
        .as_array_mut()
        .unwrap()
        .insert(0, line);
    let prepared =
        prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    let result = run_prepared(&prepared);
    let uptimes = target_uptimes(&result, 9907);
    assert_eq!(uptimes[0], 0.0, "{uptimes:?}");
    assert!(uptimes[1] > 60.0, "{uptimes:?}");
    assert_eq!(uptimes[2], 0.0, "{uptimes:?}");
}

/// A Feral Bear tanking five targets that tabs between them with Faerie Fire in its rotation
/// (production sims f5677940 and 2ef435a9, 3 November 2026): the gate no longer refuses the
/// cast at the other targets.
#[test]
fn a_bears_faerie_fire_at_other_targets_runs() {
    run("feral-bear-druid-change-target-faerie-fire");
}

/// Dreadnaught's Battlegear (8) on a Protection Warrior (production sim c6423ab0, 3 November
/// 2026): a landed hit taken below 20% health puts up Cheat Death (28846) a batch window later.
/// Under Go's rules the request matches the pinned Go engine to the last digit, Cheat Death's
/// uptime included (Go a667dce84, `GOMAXPROCS=1`, 50 iterations, seed 42). A heal with a healing
/// coefficient would take its healing bonus, which the runtime does not add, so the gate
/// refuses one.
#[test]
fn dreadnaughts_cheat_death_goes_up_below_a_fifth_of_health() {
    let (value, player) = run("protection-warrior-dreadnaught-8p");
    assert!(kinds(&value).contains(&"cheat_death"));
    assert!(aura_uptime(&player, 28846) > 0.0);
    let result = run_go_rules(&recorded("protection-warrior-dreadnaught-8p"));
    let reference = first_player(&result);
    assert_eq!(reference["dps"]["avg"].as_f64(), Some(607.046221838354));
    assert_eq!(
        reference["threat"]["avg"].as_f64(),
        Some(1363.6815012222628)
    );
    assert_eq!(aura_uptime(reference, 28846), 34.00688825306);

    let mut scaled = value.clone();
    let spells = scaled["player"]["spells"].as_array_mut().unwrap();
    let blood_craze = spells
        .iter_mut()
        .find(|spell| spell["action_id"]["spell_id"].as_i64() == Some(16488))
        .expect("Blood Craze");
    blood_craze["bonus_coefficient"] = json!(0.5);
    let prepared: PreparedV2 = serde_json::from_value(scaled).unwrap();
    let refused = check_prepared(&prepared).unwrap_err();
    assert!(
        format!("{refused:?}").contains("Cheat Death's healing taken bonus"),
        "{refused:?}"
    );
}

/// The recorded request prepared under Forever's rules as it was sent: its talents are in the
/// client's tree already.
fn prepared_as_recorded(name: &str) -> Value {
    prepare_json_with(
        recorded(name).to_string().as_bytes(),
        "rust",
        Rules::Forever,
    )
    .unwrap()
}

/// The position of the first effect of this kind whose trigger aura has this label.
fn effect_index(prepared: &Value, kind: &str, trigger_aura: &str) -> usize {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .position(|effect| effect["kind"] == kind && effect["trigger_aura"] == trigger_aura)
        .unwrap_or_else(|| panic!("no {kind} of {trigger_aura}"))
}

/// A Protection Warrior in Battlegear of Heroism (4) with Annihilator as a swap weapon
/// (production sim 55f29bc2, 18 November 2026): Warrior's Resolve rolls a one proc a minute
/// manager, which the swap rebuilds for the weapon in the hand, 1.7 sec Felstriker's 0.0283 a
/// hit against 2.4 sec Annihilator's 0.04. The gate refused the swapped chances.
#[test]
fn a_swap_rebuilds_warriors_resolve_for_the_weapon_in_hand() {
    let name = "protection-warrior-swap-warriors-resolve";
    let value = prepared_as_recorded(name);
    let index = effect_index(&value, "health_rage_proc", "Battlegear of Heroism 4P");
    let chance = |value: &Value| {
        value["effects"][index]["chances"][0]["chance"]
            .as_f64()
            .unwrap()
    };
    assert_eq!(chance(&value), 1.7 / 60.0);
    let swapped = effects(&value, "item_swap")[0]["swapped"].clone();
    let swapped_chance = swapped
        .as_array()
        .unwrap()
        .iter()
        .find(|change| change["path"] == format!("/effects/{index}/chances/0/chance"))
        .expect("the swapped set states its own chance")["value"]
        .as_f64()
        .unwrap();
    assert_eq!(swapped_chance, 2.4 / 60.0);
    // The player's rotation has no item swap line, so the fight never leaves Felstriker.
    let player = |result: &Value| first_player(result).clone();
    let resolve = |player: &Value| resource_gain(player, 450589, "ResourceTypeHealth");
    let never_swaps = player(&run_prepared(&value));
    assert!(resolve(&never_swaps) > 0.0);

    // With a swap at the pull and the reset's chances zeroed, every proc is one the swapped
    // chances rolled; without the swap the same input never procs.
    let mut swaps = recorded(name);
    let rotation = &mut swaps["raid"]["parties"][0]["players"][0]["rotation"]["priorityList"];
    rotation.as_array_mut().unwrap().insert(
        0,
        json!({"action": {"itemSwap": {"swapSet": "Swap1"}, "condition": {"cmp": {
            "lhs": {"currentTime": {}}, "op": "OpLt", "rhs": {"const": {"val": "1s"}}}}}}),
    );
    let zeroed = |mut value: Value| {
        for chance in value["effects"][index]["chances"].as_array_mut().unwrap() {
            chance["chance"] = json!(0.0);
        }
        value
    };
    let swaps = prepare_json_with(swaps.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    assert_eq!(
        effect_index(&swaps, "health_rage_proc", "Battlegear of Heroism 4P"),
        index
    );
    assert_eq!(resolve(&player(&run_prepared(&zeroed(value)))), 0.0);
    let after_swap = player(&run_prepared(&zeroed(swaps)));
    assert!(resolve(&after_swap) > 0.0, "{}", resolve(&after_swap));
    assert!(resource_gain(&after_swap, 450589, "ResourceTypeRage") > 0.0);
}

/// The same Warrior in Battlegear of Valor (5), whose Warrior's Resolve rolls the same manager:
/// the swap rebuilds it likewise.
#[test]
fn a_swap_rebuilds_battlegear_of_valors_resolve() {
    let mut request = recorded("protection-warrior-swap-warriors-resolve").to_string();
    // Wrist, waist, shoulders, hands and feet of Heroism for Valor's.
    for (heroism, valor) in [
        (226865, 16735),
        (226866, 16736),
        (226867, 16733),
        (226870, 16737),
        (226871, 16734),
    ] {
        let from = format!(r#""id":{heroism}"#);
        assert!(request.contains(&from), "{from}");
        request = request.replace(&from, &format!(r#""id":{valor}"#));
    }
    let value = prepare_json_with(request.as_bytes(), "rust", Rules::Forever).unwrap();
    let index = effect_index(&value, "health_rage_proc", "Battlegear of Valor 5P");
    let swapped = effects(&value, "item_swap")[0]["swapped"].clone();
    assert!(swapped
        .as_array()
        .unwrap()
        .iter()
        .any(|change| change["path"]
            .as_str()
            .unwrap()
            .starts_with(&format!("/effects/{index}/chances"))));
    let result = run_prepared(&value);
    assert!(resource_gain(first_player(&result), 450589, "ResourceTypeHealth") > 0.0);
}

/// A Feral Bear's Manual Crowd Pummeler opener beside Darkmoon Card: Heroism (a Droptimizer
/// candidate of production sim d8e1d281, 17 November 2026): the card's two procs a minute manager
/// is one an item swap rebuilds, which preparation had not stated. The paw keeps its 2.5 sec
/// speed under either set, so the chance stays 2 x 2.5 / 60 a hit and the card heals all fight.
#[test]
fn a_swap_beside_darkmoon_card_heroism_runs() {
    let name = "feral-bear-druid-swap-darkmoon-card-heroism";
    let value = prepared_as_recorded(name);
    let index = effect_index(&value, "health_rage_proc", "Darkmoon Card: Heroism");
    assert_eq!(
        value["effects"][index]["chances"][0]["chance"],
        json!(2.0 * 2.5 / 60.0)
    );
    let swap = effects(&value, "item_swap");
    assert_eq!(swap.len(), 1);
    assert!(!swap[0]["swapped"]
        .as_array()
        .unwrap()
        .iter()
        .any(|change| change["path"]
            .as_str()
            .unwrap()
            .starts_with(&format!("/effects/{index}/"))));
    let result = run_prepared(&value);
    let player = first_player(&result);
    assert!(player["dps"]["avg"].as_f64().unwrap() > 0.0);
    assert!(resource_gain(player, 23682, "ResourceTypeHealth") > 0.0);
}

/// A Survival Hunter's rotation names the target of each Serpent Sting (13555) on three targets
/// (production sim ccd9cbc9, 6 December 2026): the first target's inside 5 sec and the second's
/// from 14 to 17 sec, each while that target's own dot is down. Each cast lands on the target it
/// names and the dot ticks there. The second target's window fits one sting, and the hunter is
/// in melee range for part of it, so it takes at most one a fight. The third target's sting is
/// asked for at 26 sec exactly, an instant the rotation never evaluates at, so it never casts.
#[test]
fn a_hunter_casts_serpent_sting_at_the_target_it_names() {
    let (_, player) = run("survival-hunter-serpent-sting-other-targets");
    let casts = casts_by_target(&player, 13555);
    let damage = damage_by_target(&player, 13555, 0);
    assert!(casts.len() >= 3, "{casts:?}");
    assert_eq!(casts[0], 50.0, "one sting a fight on the first target");
    assert!(casts[1] > 0.0 && casts[1] <= 50.0, "{casts:?}");
    assert!(damage[0] > 0.0 && damage[1] > 0.0, "{damage:?}");
    // A sting on the second target ticks as hard as one on the first.
    let (first, second) = (damage[0] / casts[0], damage[1] / casts[1]);
    assert!(
        (second / first - 1.0).abs() < 0.1,
        "{first} against {second}"
    );
    assert_eq!(casts[2], 0.0, "{casts:?}");
}

/// The same hunter on five targets (production sim 3e97089c) spreads the sting with sequence
/// steps that name the third, fourth and fifth targets: each of them takes its own sting.
#[test]
fn a_hunters_sequence_steps_cast_serpent_sting_at_other_targets() {
    let (_, player) = run("survival-hunter-serpent-sting-sequence-other-targets");
    let casts = casts_by_target(&player, 13555);
    let damage = damage_by_target(&player, 13555, 0);
    assert!(casts.len() >= 5, "{casts:?}");
    for target in 2..5 {
        assert!(casts[target] > 0.0, "target {target}: {casts:?}");
        assert!(damage[target] > 0.0, "target {target}: {damage:?}");
    }
}

/// A Hunter spell outside the shots and Serpent Sting stays refused at a target past the first:
/// the same rotation with Strider Kick (1317257) named at the second target.
#[test]
fn a_hunters_melee_ability_at_another_target_is_refused() {
    let value = edited(
        "survival-hunter-serpent-sting-other-targets",
        &[(
            "\"castSpell\":{\"spellId\":{\"spellId\":1317257}}",
            "\"castSpell\":{\"spellId\":{\"spellId\":1317257},\"target\":{\"index\":1,\"type\":\"Target\"}}",
        )],
    );
    let prepared = prepare_json_with(value.to_string().as_bytes(), "rust", Rules::Forever).unwrap();
    let prepared: PreparedV2 = serde_json::from_value(prepared).unwrap();
    let refusal = format!("{:?}", check_prepared(&prepared).unwrap_err());
    assert!(
        refusal.contains("1317257 at a target past the first is not supported for ClassHunter yet"),
        "{refusal}"
    );
}
