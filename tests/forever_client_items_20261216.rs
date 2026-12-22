//! Raid drops whose Forever tooltips Wowhead reveals since 16 December 2026, from the live rows of
//! hotfix push 114977 (Hyjal Summit and the Barrow Deeps). The app refused players who wore three
//! of them: Phantom Commander Cloak, Skywarden Pendant and Mask of the Dreadmother.
//!
//! The tests dress the Elemental Shaman of `fixtures/forever-gaps/elemental-shaman-the-elements`
//! in one piece and read what it adds over the empty slot.
use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};

const HEAD: usize = 0;
const NECK: usize = 1;
const BACK: usize = 3;
const CHEST: usize = 4;
const LEGS: usize = 8;
const FEET: usize = 9;
const TRINKET: usize = 12;

fn prepare(slot: usize, item: i32, target: &str) -> Value {
    let mut request: Value = serde_json::from_str(include_str!(
        "../fixtures/forever-gaps/elemental-shaman-the-elements.request.json"
    ))
    .unwrap();
    let gear = &mut request["raid"]["parties"][0]["players"][0]["equipment"]["items"];
    gear[slot] = json!({ "id": item });
    for enemy in request["encounter"]["targets"].as_array_mut().unwrap() {
        enemy["mobType"] = json!(target);
    }
    prepare_json_with(request.to_string().as_bytes(), "raid", Rules::Forever).unwrap()
}

/// What the piece adds to each stat over the empty slot, against one creature type.
fn adds(slot: usize, item: i32, target: &str, stats: &[(&str, f64)]) {
    let empty = prepare(slot, 0, target);
    let worn = prepare(slot, item, target);
    for (stat, expected) in stats {
        let value = |p: &Value| p["player"]["stats"][stat].as_f64().unwrap_or(0.0);
        let got = value(&worn) - value(&empty);
        assert!((got - expected).abs() < 1e-9, "item {item} {stat}: {got}");
    }
}

/// The ratings and armor no talent or buff of the fixture scales (Agility adds armor of its own, so
/// the armor is read on the one piece without Agility).
#[test]
fn the_revealed_raid_drops_carry_their_tooltip_stats() {
    let beast = "MobTypeBeast";
    adds(BACK, 278_259, beast, &[("MeleeHitRating", 0.0)]);
    adds(NECK, 278_298, beast, &[("MeleeHitRating", 10.0)]);
    adds(FEET, 278_456, beast, &[("Armor", 144.0)]);
    adds(FEET, 278_480, beast, &[("MeleeCritRating", 14.0)]);
    adds(HEAD, 278_936, beast, &[("DefenseRating", 10.0)]);
    adds(LEGS, 279_488, beast, &[("MeleeHitRating", 10.0)]);
}

/// The December 17 Forever planner agrees with both level 60 tooltips. In particular,
/// the harness adds 44 healing in total, including its 15 spell power.
#[test]
fn the_demonhide_harness_and_hood_of_fractured_halls_prepare_their_ratings() {
    let beast = "MobTypeBeast";
    adds(
        CHEST,
        278_608,
        beast,
        &[
            ("Armor", 215.0),
            ("HealingPower", 44.0),
            ("SpellDamage", 15.0),
            ("MeleeCritRating", 14.0),
            ("SpellCritRating", 14.0),
        ],
    );
    adds(
        HEAD,
        278_972,
        beast,
        &[("MeleeHitRating", 17.0), ("SpellHitRating", 17.0)],
    );
}

/// The spell damage a piece adds against one creature type, if any.
fn versus(slot: usize, item: i32, aura: &str, target: &str) -> Option<f64> {
    prepare(slot, item, target)["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "mob_type_bonus" && effect["aura"] == aura)
        .map(|effect| effect["spell_damage"].as_f64().unwrap())
}

/// Old Gloomlurker Eye: 35 spell damage against Elementals; its use only detects stealth.
#[test]
fn the_gloomlurker_eye_counts_against_elementals_only() {
    let aura = "Old Gloomlurker Eye";
    assert_eq!(
        versus(TRINKET, 278_419, aura, "MobTypeElemental"),
        Some(35.0)
    );
    assert_eq!(versus(TRINKET, 278_419, aura, "MobTypeBeast"), None);
}

/// Wild God's Blessing: 53 spell damage against Beasts and nothing against Undead.
#[test]
fn the_wild_gods_blessing_counts_against_beasts_only() {
    let aura = "Wild God's Blessing";
    assert_eq!(versus(TRINKET, 291_869, aura, "MobTypeBeast"), Some(53.0));
    assert_eq!(versus(TRINKET, 291_869, aura, "MobTypeUndead"), None);
}

/// The Barrow Deeps' last drops, listed since 16 December 2026: the ratings and haste their
/// tooltips state, for pieces an Elemental Shaman can wear.
#[test]
fn the_last_barrow_deeps_drops_carry_their_tooltip_stats() {
    const FINGER: usize = 10;
    let beast = "MobTypeBeast";
    adds(FINGER, 278_945, beast, &[("ExpertiseRating", 9.0)]);
    adds(
        FINGER,
        278_981,
        beast,
        &[("MeleeHitRating", 12.0), ("SpellPiercing", 3.0)],
    );
    adds(FINGER, 279_499, beast, &[("ArcaneDamage", 37.0)]);
    adds(NECK, 278_980, beast, &[("MeleeHitRating", 16.0)]);
    adds(
        NECK,
        279_498,
        beast,
        &[("MeleeCritRating", 21.0), ("ExpertiseRating", 10.0)],
    );
}

/// Every one of the twenty is an item the engine takes. Riftbite's and Buriza-Do Kyanon's chances
/// on hit and Idol of Primal Attraction's longer Rake state no rate, so they are worn without them.
#[test]
fn the_last_barrow_deeps_drops_are_not_refused() {
    let slots = [
        (4, &[278_964][..]),
        (6, &[278_943, 278_978]),
        (7, &[278_941, 278_971, 279_503]),
        (FEET, &[278_937, 278_966]),
        (TRINKET, &[278_975]),
        (14, &[269_027, 278_665, 278_670, 278_671]),
        (16, &[278_957, 278_969]),
    ];
    for (slot, items) in slots {
        for item in items {
            prepare(slot, *item, "MobTypeDemon");
        }
    }
}

/// The other level 60 raid pieces the live client lists: their stats, and what each is worn without is
/// in `docs/mechanics.md`.
#[test]
fn the_other_raid_pieces_are_not_refused() {
    let slots = [
        (6, &[278_545][..]),
        (7, &[280_209]),
        (4, &[278_452]),
        (FEET, &[278_238, 278_501]),
        (10, &[280_213]),
        (TRINKET, &[278_476, 278_487]),
        (14, &[266_151, 266_153, 280_207]),
        (16, &[278_278, 278_460]),
    ];
    for (slot, items) in slots {
        for item in items {
            prepare(slot, *item, "MobTypeBeast");
        }
    }
    let beast = "MobTypeBeast";
    adds(
        10,
        280_213,
        beast,
        &[("HealingPower", 40.0), ("SpellDamage", 13.0)],
    );
}

/// Thornrot Treads' "Reduces the Mana cost of spells by 1%." (1306650): every magic spell that costs
/// mana costs 1% less than in the bare slot, and nothing else changes price.
#[test]
fn thornrot_treads_take_a_hundredth_off_mana_costs() {
    let costs = |item: i32| -> Vec<(Value, f64)> {
        prepare(FEET, item, "MobTypeBeast")["player"]["spells"]
            .as_array()
            .unwrap()
            .iter()
            .map(|spell| {
                (
                    spell["action_id"].clone(),
                    spell["cost"]["percent_modifier"].as_f64().unwrap_or(0.0),
                )
            })
            .collect()
    };
    let (bare, worn) = (costs(0), costs(278_238));
    assert_eq!(bare.len(), worn.len());
    let mut cheaper = 0;
    for ((id, before), (_, after)) in bare.iter().zip(&worn) {
        if (after - before * 0.99).abs() < 1e-9 && *before > 0.0 {
            cheaper += 1;
        } else {
            assert_eq!(before, after, "{id}");
        }
    }
    assert!(cheaper > 5, "only {cheaper} spells cost less");
}

/// Bark of the Scale and Shard of the Scale together: 10 to every resistance, and 53 spell damage
/// against Dragonkin beside the 33 each trinket has of its own.
#[test]
fn the_scale_of_the_gods_pair_follows_the_live_set() {
    let pair = |target: &str| {
        let mut request: Value = serde_json::from_str(include_str!(
            "../fixtures/forever-gaps/elemental-shaman-the-elements.request.json"
        ))
        .unwrap();
        let gear = &mut request["raid"]["parties"][0]["players"][0]["equipment"]["items"];
        gear[TRINKET] = json!({ "id": 278_476 });
        gear[TRINKET + 1] = json!({ "id": 17_064 });
        for enemy in request["encounter"]["targets"].as_array_mut().unwrap() {
            enemy["mobType"] = json!(target);
        }
        let prepared =
            prepare_json_with(request.to_string().as_bytes(), "raid", Rules::Forever).unwrap();
        prepared["effects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|effect| effect["kind"] == "mob_type_bonus")
            .map(|effect| effect["spell_damage"].as_f64().unwrap())
            .sum::<f64>()
    };
    assert_eq!(pair("MobTypeDragonkin") - pair("MobTypeBeast"), 119.0);
}

/// Level 60 Forever items revealed in the December 16 planner refresh.
/// Check the ratings and armor that this Shaman's buffs do not scale.
#[test]
fn december_sixteenth_evening_items_reach_preparation() {
    const SHOULDER: usize = 2;
    const WRIST: usize = 5;
    const HANDS: usize = 6;
    const FINGER: usize = 10;
    let beast = "MobTypeBeast";
    adds(FEET, 278_556, beast, &[("Armor", 74.0)]);
    adds(HEAD, 278_940, beast, &[("Armor", 87.0)]);
    adds(
        SHOULDER,
        278_946,
        beast,
        &[("MeleeHitRating", 15.0), ("MeleeCritRating", 14.0)],
    );
    adds(WRIST, 278_977, beast, &[("MeleeHitRating", 15.0)]);
    adds(
        HANDS,
        278_988,
        beast,
        &[("MeleeHitRating", 12.0), ("SpellPiercing", 4.0)],
    );
    adds(LEGS, 278_967, beast, &[("MeleeCritRating", 14.0)]);
    adds(FINGER, 280_212, beast, &[("MeleeHitRating", 16.0)]);
}

#[test]
fn final_judgment_adds_spell_damage_only_against_humanoids() {
    let aura = "Footpads of Final Judgment";
    assert_eq!(versus(FEET, 278_976, aura, "MobTypeHumanoid"), Some(30.0));
    assert_eq!(versus(FEET, 278_976, aura, "MobTypeDemon"), None);
}

/// The level 60 Forever tooltip for item 278948 gives 1.1% hit and 1.1% attack and cast speed.
#[test]
fn destructive_bindings_add_hit_and_speed_over_an_empty_wrist() {
    let empty = prepare(5, 0, "MobTypeBeast");
    let worn = prepare(5, 278_948, "MobTypeBeast");
    for stat in ["MeleeHitRating", "SpellHitRating"] {
        let rating = |p: &Value| p["player"]["stats"][stat].as_f64().unwrap();
        assert_eq!(rating(&worn) - rating(&empty), 11.0);
    }
    let melee = |p: &Value| p["melee"]["melee_speed_multiplier"].as_f64().unwrap();
    let cast = |p: &Value| p["player"]["cast_speed"].as_f64().unwrap();
    assert!((melee(&worn) / melee(&empty) - 1.011).abs() < 1e-9);
    assert!((cast(&empty) / cast(&worn) - 1.011).abs() < 1e-9);
}

/// The level 60 tooltips for the two epic Bough stages changed in Forever build 71542.
#[test]
fn the_bough_gains_healing_and_spell_damage_when_purified() {
    let beast = "MobTypeBeast";
    for (id, healing, damage) in [(266_151, 176.0, 58.0), (266_152, 184.0, 61.0)] {
        adds(
            14,
            id,
            beast,
            &[("HealingPower", healing), ("SpellDamage", damage)],
        );
    }
}

fn unbuffed_piece(slot: usize, id: i32) -> Value {
    let mut request: Value = serde_json::from_str(include_str!(
        "../fixtures/forever-gaps/retribution-paladin-seal-of-justice.request.json"
    ))
    .unwrap();
    let player = &mut request["raid"]["parties"][0]["players"][0];
    player["equipment"]["items"][slot] = json!({ "id": id });
    player["buffs"] = json!({});
    player["talentsString"] = json!("");
    prepare_json_with(request.to_string().as_bytes(), "raid", Rules::Forever).unwrap()
}

/// The level 60 Forever tooltip on December 21 gives 1.2% less dodge and parry.
/// This is 12 expertise rating. Defense is a separate stat.
#[test]
fn doomwarden_spaulders_add_defense_and_expertise() {
    let empty = unbuffed_piece(2, 0);
    let worn = unbuffed_piece(2, 278_987);
    for (stat, expected) in [
        ("Strength", 17.0),
        ("Stamina", 24.0),
        ("Armor", 161.0),
        ("ExpertiseRating", 12.0),
        ("DefenseRating", 9.0),
    ] {
        let value = |p: &Value| p["player"]["stats"][stat].as_f64().unwrap_or(0.0);
        let got = value(&worn) - value(&empty);
        assert!((got - expected).abs() < 1e-9, "{stat}: {got}");
    }
}

/// Armplates of Dominion, level 60 Forever tooltip and planner on December 22.
/// The 1.1% reduction to dodge and parry is 11 expertise rating.
#[test]
fn armplates_of_dominion_add_strength_stamina_armor_and_expertise() {
    let empty = unbuffed_piece(5, 0);
    let worn = unbuffed_piece(5, 278_685);
    for (stat, expected) in [
        ("Strength", 23.0),
        ("Stamina", 10.0),
        ("Armor", 370.0),
        ("ExpertiseRating", 11.0),
    ] {
        let value = |p: &Value| p["player"]["stats"][stat].as_f64().unwrap_or(0.0);
        let got = value(&worn) - value(&empty);
        assert!((got - expected).abs() < 1e-9, "{stat}: {got}");
    }
}

/// Worldbreaker Belt, Forever level 60 tooltip and planner on December 20.
/// The half point of critical strike chance is seven melee crit rating.
#[test]
fn worldbreaker_belt_adds_physical_crit_and_both_spell_stats() {
    let empty = unbuffed_piece(7, 0);
    let worn = unbuffed_piece(7, 278_989);
    for (stat, expected) in [
        ("Strength", 27.0),
        ("Stamina", 8.0),
        ("Intellect", 8.0),
        ("Armor", 458.0),
        ("HealingPower", 13.0),
        ("SpellDamage", 13.0),
        ("MeleeCritRating", 7.0),
    ] {
        let value = |p: &Value| p["player"]["stats"][stat].as_f64().unwrap_or(0.0);
        let got = value(&worn) - value(&empty);
        assert!((got - expected).abs() < 1e-9, "{stat}: {got}");
    }
}

/// Each seal hit can roll both Split and Shadow Oil, subject to the oil cooldown.
/// The two requests differ only in the Paladin's position relative to the target.
#[test]
fn split_rolls_on_seal_hits_and_triples_its_ticks_from_the_front() {
    use forever_engine::{contracts::prepared_v2::PreparedV2, prepare_json, simulate_prepared};

    for (front, multiplier) in [(false, 1.0), (true, 3.0)] {
        let mut request: Value = serde_json::from_str(include_str!(
            "../fixtures/forever-gaps/retribution-paladin-shadow-oil-20261205.request.json"
        ))
        .unwrap();
        request["simOptions"]["iterations"] = json!(20);
        request["simOptions"]["randomSeed"] = json!("42");
        request["simOptions"]["debugFirstIteration"] = json!(false);
        let player = &mut request["raid"]["parties"][0]["players"][0];
        let weapon = player["equipment"]["items"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|item| item["id"] == 9449)
            .unwrap();
        *weapon = json!({"id": 280207});
        player["inFrontOfTarget"] = json!(front);
        let prepared = prepare_json(&serde_json::to_vec(&request).unwrap(), "split").unwrap();
        let spells = prepared["player"]["spells"].as_array().unwrap();
        let effect = |name: &str| {
            prepared["effects"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["trigger_aura"] == name)
                .unwrap()
        };
        let split = effect("Amalgamation Splitter");
        let oil = effect("Shadow Oil (main hand)");
        for seal in [25713, 20418] {
            let index = spells
                .iter()
                .position(|s| s["action_id"]["spell_id"] == seal)
                .unwrap();
            assert!(split["trigger_spells"]
                .as_array()
                .unwrap()
                .contains(&json!(index)));
            assert!(oil["trigger_spells"]
                .as_array()
                .unwrap()
                .contains(&json!(index)));
        }
        for chance in split["chances"].as_array().unwrap() {
            assert_eq!(chance["chance"], 2.25 * 2.0 / 60.0);
        }
        let spell = &spells[split["spell"].as_u64().unwrap() as usize];
        assert_eq!(spell["action_id"]["spell_id"], 1308463);
        assert_eq!(spell["damage_multiplier"], multiplier);
        assert_eq!(spell["dot"]["base_tick_count"], 5);
        assert_eq!(spell["dot"]["base_tick_length_ns"], 1_000_000_000);
        assert_eq!(split["periodic"]["tick_base"], 14.0);
        assert_eq!(split["periodic"]["application"], "magic_hit");

        let typed: PreparedV2 = serde_json::from_value(prepared).unwrap();
        let result = simulate_prepared(&typed).unwrap().result;
        let actions = &result["raidMetrics"]["parties"][0]["players"][0]["actions"];
        let split = actions
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["id"]["spellId"] == 1308463)
            .unwrap();
        let ticks = &split["targets"][0]["tickRange"];
        // The fixture's target takes 10% more Shadow damage.
        assert!(ticks["count"].as_f64().unwrap() > 0.0);
        for bound in ["min", "max"] {
            assert!((ticks[bound].as_f64().unwrap() - 14.0 * multiplier * 1.1).abs() < 1e-8);
        }
    }
}

#[test]
fn split_in_the_off_hand_rolls_only_on_its_swing_and_its_half_of_whirlwind() {
    let mut request: Value = serde_json::from_str(include_str!(
        "../fixtures/forever-gaps/dps-warrior-rumination.request.json"
    ))
    .unwrap();
    request["raid"]["parties"][0]["players"][0]["equipment"]["items"][15] = json!({ "id": 280207 });
    let prepared =
        forever_engine::prepare_json(&serde_json::to_vec(&request).unwrap(), "split-oh").unwrap();
    let spells = &prepared["player"]["spells"];
    let split = prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["trigger_aura"] == "Amalgamation Splitter")
        .unwrap();
    let rolls: Vec<_> = split["chances"]
        .as_array()
        .unwrap()
        .iter()
        .map(|roll| {
            assert_eq!(roll["chance"], 0.075);
            spells[roll["spell"].as_u64().unwrap() as usize]["action_id"].clone()
        })
        .collect();
    assert_eq!(rolls.len(), 2);
    assert!(rolls.contains(&json!({"other_id": "OtherActionAttack", "tag": 2})));
    assert!(rolls.contains(&json!({"spell_id": 1680, "tag": 2})));
}
