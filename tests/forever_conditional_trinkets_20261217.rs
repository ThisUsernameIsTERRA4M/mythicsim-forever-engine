//! Trinket bonuses that hold only against some enemies or in some areas, applied when the
//! request's encounter says they hold (`docs/mechanics.md`, December 17, 2026 conditional
//! trinkets). The evidence is the Forever client 1.60.1.71427 (Spell descriptions, ItemEffect)
//! beside the pinned rows' SpellEffect base points and Wowhead's Forever tooltips of 17 December
//! 2026; each number is cited where it is applied (`src/prepare/forever_effect_items.rs`).
//!
//! - Against a creature family (`Target.creature_families`, a Rust-only field): Heart of
//!   Wyrmthalak 3 times against Orcs, Darkmoon Card: Maelstrom twice against Aquatic enemies,
//!   Highborne Research Tablet twice against Naga and Satyrs, Bolt's Charged Eyeball 3 times
//!   against Dinosaurs, Smokey's Lighter and Everlook Pathcarver twice against Plants, Grass Killer
//!   3 times against Plants, and Hand of Justice's extra attack 3 times as likely against Dwarves.
//! - Against a creature type (`mobType`): Counterattack Lodestone's 30 more attack power against
//!   Mechanical targets and Flamebreak Talisman's second 33 Agility against Elementals.
//! - In an area (`encounter.areaTypes`): Molten and Frozen Heart of the Mountain, Mark of Tyranny,
//!   Second Wind, Sanctified Orb, Briarwood Reed and The Lion Horn of Stormwind.
//!
//! The characters are the Enhancement Shaman and the Protection Paladin of
//! `fixtures/class-tuning-20261204`, each wearing the trinket beside their own gear.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared,
    PrepareError, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const SHAMAN: &str = "class-tuning-20261204/enhancement-shaman";
const PALADIN: &str = "class-tuning-20261204/protection-paladin";
/// The shaman's two-hand mace, which a weapon under test replaces.
const SHAMAN_WEAPON: i64 = 9449;

fn request(fixture: &str) -> Value {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("fixtures/{fixture}.request.json"));
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(20);
    // Without the fixture's item swap, which describes an item bonus even where it is zero.
    let player = player(&mut request).as_object_mut().unwrap();
    player.remove("itemSwap");
    player.insert("enableItemSwap".to_string(), json!(false));
    request
}

fn player(request: &mut Value) -> &mut Value {
    &mut request["raid"]["parties"][0]["players"][0]
}

/// The fixture's character with this trinket in its second trinket slot.
fn wearing(fixture: &str, item: i64) -> Value {
    let mut request = request(fixture);
    player(&mut request)["equipment"]["items"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": item }));
    request
}

/// The shaman wielding this weapon in place of its own.
fn wielding(item: i64) -> Value {
    let mut request = request(SHAMAN);
    for slot in player(&mut request)["equipment"]["items"]
        .as_array_mut()
        .unwrap()
    {
        if slot["id"] == SHAMAN_WEAPON {
            *slot = json!({ "id": item });
        }
    }
    request
}

fn with_families(mut request: Value, families: &[&str]) -> Value {
    for target in request["encounter"]["targets"].as_array_mut().unwrap() {
        target["creatureFamilies"] = json!(families);
    }
    request
}

fn with_mob_type(mut request: Value, mob_type: &str) -> Value {
    for target in request["encounter"]["targets"].as_array_mut().unwrap() {
        target["mobType"] = json!(mob_type);
    }
    request
}

fn with_areas(mut request: Value, areas: &[&str]) -> Value {
    request["encounter"]["areaTypes"] = json!(areas);
    request
}

fn prepared_with(request: &Value, rules: Rules) -> Value {
    let value = prepare_json_with(request.to_string().as_bytes(), "rust", rules)
        .unwrap_or_else(|err| panic!("{err}"));
    let gated: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&gated).unwrap_or_else(|err| panic!("{err:?}"));
    value
}

fn prepared(request: &Value) -> Value {
    prepared_with(request, Rules::Forever)
}

/// The prepared input without the request's hash, which every change to the request moves.
fn unhashed(mut prepared: Value) -> Value {
    prepared.as_object_mut().unwrap().remove("request_sha256");
    prepared
}

fn simulate(prepared: &Value) -> Value {
    let gated: PreparedV2 = serde_json::from_value(prepared.clone()).unwrap();
    let result = simulate_prepared(&gated).unwrap().result;
    result["raidMetrics"]["parties"][0]["players"][0].clone()
}

/// A field of the player's actions with this spell id, summed over every tag and target.
fn total(player: &Value, id: i64, field: &str) -> f64 {
    player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"]["spellId"].as_i64() == Some(id))
        .flat_map(|action| action["targets"].as_array().unwrap())
        .map(|target| target[field].as_f64().unwrap_or(0.0))
        .sum()
}

/// The damage multiplier of the player's spell with this spell id.
fn damage_multiplier(prepared: &Value, spell_id: i64) -> f64 {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|spell| spell["action_id"]["spell_id"] == spell_id)
        .unwrap_or_else(|| panic!("spell {spell_id}"))["damage_multiplier"]
        .as_f64()
        .unwrap()
}

/// The prepared effects of this kind for this item or trigger aura.
fn effects<'a>(prepared: &'a Value, kind: &str, key: &str, value: Value) -> Vec<&'a Value> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|effect| effect["kind"] == kind && effect[key] == value)
        .collect()
}

fn effect<'a>(prepared: &'a Value, kind: &str, key: &str, value: Value) -> &'a Value {
    let found = effects(prepared, kind, key, value.clone());
    assert_eq!(found.len(), 1, "{kind} {key} {value}");
    found[0]
}

fn stat(prepared: &Value, name: &str) -> f64 {
    prepared["player"]["stats"][name].as_f64().unwrap_or(0.0)
}

fn refusal(request: &Value) -> String {
    match prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever) {
        Err(PrepareError::Refused(refusal)) => refusal.to_string(),
        Err(err) => err.to_string(),
        Ok(_) => panic!("expected a refusal"),
    }
}

// ---------------------------------------------------------------------------------------------
// The request contract.
// ---------------------------------------------------------------------------------------------

/// A family the enum lacks is refused, as an unknown `mobType` is; so is a bare name.
#[test]
fn an_unknown_family_is_refused() {
    let plain = wearing(SHAMAN, 22321);
    for name in ["CreatureFamilyGnoll", "Orc"] {
        let refused = refusal(&with_families(plain.clone(), &[name]));
        assert!(refused.contains("unknown enum value"), "{name}: {refused}");
    }
    let refused = refusal(&with_mob_type(plain, "MobTypeOrc"));
    assert!(refused.contains("unknown enum value"), "{refused}");
}

/// A target with no families, an empty list or only the unknown family prepares exactly as a
/// request without the field.
#[test]
fn no_family_is_the_plain_request() {
    let plain = wearing(SHAMAN, 22321);
    let base = unhashed(prepared(&plain));
    for families in [&[][..], &["CreatureFamilyUnknown"][..]] {
        assert_eq!(
            unhashed(prepared(&with_families(plain.clone(), families))),
            base,
            "{families:?}"
        );
    }
}

/// A family no item of the character names changes nothing either.
#[test]
fn an_unnamed_family_changes_nothing() {
    let plain = wearing(SHAMAN, 22321);
    assert_eq!(
        unhashed(prepared(&with_families(
            plain.clone(),
            &["CreatureFamilyTroll"]
        ))),
        unhashed(prepared(&plain))
    );
}

// ---------------------------------------------------------------------------------------------
// Damage against a creature family.
// ---------------------------------------------------------------------------------------------

/// Each proc's hit takes its multiplier against a target of a family it names, and only then.
#[test]
fn a_proc_deals_its_multiple_to_its_families() {
    let cases: [(i64, i64, &[&str], f64); 4] = [
        // Heart of Wyrmthalak's Flame Lash, 3 times against Orcs (SpellEffect 1351927).
        (22321, 27655, &["CreatureFamilyOrc"], 3.0),
        // Darkmoon Card: Maelstrom's Lightning Strike, twice against Aquatic enemies.
        (19289, 23687, &["CreatureFamilyAquatic"], 2.0),
        // Highborne Research Tablet's Ancient Power, twice against Naga and Satyrs.
        (
            260205,
            1265634,
            &["CreatureFamilyNaga", "CreatureFamilySatyr"],
            2.0,
        ),
        // Bolt's Charged Eyeball's Grounded Electroshock, 3 times against Dinosaurs.
        (280032, 1315996, &["CreatureFamilyDinosaur"], 3.0),
    ];
    for (item, spell, families, multiplier) in cases {
        let plain = wearing(SHAMAN, item);
        assert_eq!(damage_multiplier(&prepared(&plain), spell), 1.0, "{item}");
        for family in families {
            let versus = prepared(&with_families(plain.clone(), &[family]));
            assert_eq!(
                damage_multiplier(&versus, spell),
                multiplier,
                "{item} {family}"
            );
        }
        // Beside another family the target is still one of them.
        let both = prepared(&with_families(
            plain.clone(),
            &["CreatureFamilyTroll", families[0]],
        ));
        assert_eq!(damage_multiplier(&both, spell), multiplier, "{item}");
        let other = prepared(&with_families(plain.clone(), &["CreatureFamilyTroll"]));
        assert_eq!(damage_multiplier(&other, spell), 1.0, "{item}");
        // The reference's rules read no family. They refuse the eyeball, a live client item.
        if item == 280032 {
            continue;
        }
        let reference = prepared_with(&with_families(plain, families), Rules::GoReference);
        assert!(
            reference["player"]["spells"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|s| s["action_id"]["spell_id"] == spell)
                .all(|s| s["damage_multiplier"] == 1.0),
            "{item}"
        );
    }
}

/// Grass Killer (Deadhead Blade, Brush Cutter, Weed Whacker) and Rotcleaver triple against Plants.
#[test]
fn the_plant_weapons_triple_against_plants() {
    for (item, spell) in [
        (274271, 1293518),
        (274265, 1293518),
        (274270, 1293568),
        (278217, 1306622),
    ] {
        let plain = wielding(item);
        assert_eq!(damage_multiplier(&prepared(&plain), spell), 1.0, "{item}");
        let versus = prepared(&with_families(plain, &["CreatureFamilyPlant"]));
        assert_eq!(damage_multiplier(&versus, spell), 3.0, "{item}");
    }
}

/// Heart of Wyrmthalak's hits against an Orc deal 3 times as much in a fight as well.
#[test]
fn flame_lash_deals_three_times_as_much_to_an_orc() {
    let plain = wearing(SHAMAN, 22321);
    let mut runs = Vec::new();
    for request in [plain.clone(), with_families(plain, &["CreatureFamilyOrc"])] {
        let mut request = request;
        request["simOptions"]["iterations"] = json!(200);
        let player = simulate(&prepared(&request));
        let hits = total(&player, 27655, "hits") + total(&player, 27655, "crits");
        runs.push(total(&player, 27655, "damage") / hits);
    }
    let ratio = runs[1] / runs[0];
    assert!((2.85..3.15).contains(&ratio), "{runs:?}");
}

/// Smokey's Lighter's and Everlook Pathcarver's uses deal twice as much to Plants.
#[test]
fn the_plant_uses_double_against_plants() {
    for item in [13171, 274759] {
        let plain = wearing(SHAMAN, item);
        let scale = |prepared: &Value| {
            effect(prepared, "damage_on_use", "item_id", json!(item))["direct"]["scale"]
                .as_f64()
                .unwrap()
        };
        assert_eq!(scale(&prepared(&plain)), 1.0, "{item}");
        let versus = prepared(&with_families(plain.clone(), &["CreatureFamilyPlant"]));
        assert_eq!(scale(&versus), 2.0, "{item}");
        let reference = prepared_with(
            &with_families(plain, &["CreatureFamilyPlant"]),
            Rules::GoReference,
        );
        assert_eq!(scale(&reference), 1.0, "{item}");
    }
}

/// Hand of Justice's extra attack: 1% a landed melee hit, 3% against Dwarves.
#[test]
fn hand_of_justice_is_three_times_as_likely_against_dwarves() {
    let plain = wearing(SHAMAN, 11815);
    let chance = |prepared: &Value| {
        effect(
            prepared,
            "extra_attack_proc",
            "trigger_aura",
            json!("Hand of Justice"),
        )["proc_chance"]
            .as_f64()
            .unwrap()
    };
    assert_eq!(chance(&prepared(&plain)), 0.01);
    assert_eq!(
        chance(&prepared(&with_families(
            plain.clone(),
            &["CreatureFamilyDwarf"]
        ))),
        0.03
    );
    assert_eq!(
        chance(&prepared(&with_families(plain, &["CreatureFamilyOrc"]))),
        0.01
    );
}

// ---------------------------------------------------------------------------------------------
// Against a creature type.
// ---------------------------------------------------------------------------------------------

/// Counterattack Lodestone: +30 attack power always, and 30 more, melee and ranged, when every
/// target is Mechanical (Spell 1318938: auras 102 and 131 of 30 on creature type mask 256).
#[test]
fn the_lodestone_doubles_its_attack_power_against_mechanical_targets() {
    let plain = wearing(SHAMAN, 18537);
    let bonus = |prepared: &Value| {
        effects(
            prepared,
            "mob_type_bonus",
            "aura",
            json!("Counterattack Lodestone"),
        )
        .first()
        .map(|effect| {
            (
                effect["attack_power"].as_f64().unwrap(),
                effect["ranged_attack_power"].as_f64().unwrap(),
            )
        })
    };
    let base = prepared(&plain);
    assert_eq!(bonus(&base), None);
    let mechanical = prepared(&with_mob_type(plain.clone(), "MobTypeMechanical"));
    assert_eq!(bonus(&mechanical), Some((30.0, 30.0)));
    let undead = prepared(&with_mob_type(plain, "MobTypeUndead"));
    assert_eq!(bonus(&undead), None);
    let without = prepared(&request(SHAMAN));
    assert_eq!(
        stat(&base, "AttackPower") - stat(&without, "AttackPower"),
        30.0
    );
}

/// Flamebreak Talisman: 33 Agility for 30 sec, 66 when every target is an Elemental.
#[test]
fn flamebreak_grants_the_second_33_against_elementals() {
    let plain = wearing(SHAMAN, 280071);
    let gain = |prepared: &Value| {
        effect(prepared, "temporary_stats", "item_id", json!(280071))["gain_log"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert!(gain(&prepared(&plain)).contains("\"Agility\": 33.000"));
    assert!(
        gain(&prepared(&with_mob_type(plain.clone(), "MobTypeElemental")))
            .contains("\"Agility\": 66.000")
    );
    assert!(gain(&prepared(&with_mob_type(plain, "MobTypeDemon"))).contains("\"Agility\": 33.000"));
}

// ---------------------------------------------------------------------------------------------
// In an area.
// ---------------------------------------------------------------------------------------------

/// The gain line of an item's temporary stats.
fn gain(prepared: &Value, item: i64) -> String {
    effect(prepared, "temporary_stats", "item_id", json!(item))["gain_log"]
        .as_str()
        .unwrap()
        .to_string()
}

/// The use buffs doubled in an area: Molten Heart of the Mountain's attack power in Volcanic
/// areas, Frozen Heart of the Mountain's Frost and Shadow damage in Snowy ones, Mark of Tyranny's
/// health in Strongholds and Cities; each the row's amount anywhere else.
#[test]
fn the_area_use_buffs_double_in_their_areas() {
    let cases: [(i64, &str, &str, &str, &str); 3] = [
        (
            249470,
            "AreaTypeVolcanic",
            "\"AttackPower\": 55.000",
            "\"AttackPower\": 110.000",
            "AreaTypeSnowy",
        ),
        (
            249469,
            "AreaTypeSnowy",
            "\"FrostDamage\": 29.000",
            "\"FrostDamage\": 58.000",
            "AreaTypeVolcanic",
        ),
        (
            13966,
            "AreaTypeStrongholdsCities",
            "\"Health\": 620.000",
            "\"Health\": 1240.000",
            "AreaTypeHaunted",
        ),
    ];
    for (item, area, base, doubled, other) in cases {
        let plain = wearing(SHAMAN, item);
        assert!(gain(&prepared(&plain), item).contains(base), "{item}");
        let inside = prepared(&with_areas(plain.clone(), &[area]));
        assert!(gain(&inside, item).contains(doubled), "{item}");
        let outside = prepared(&with_areas(plain, &[other]));
        assert!(gain(&outside, item).contains(base), "{item}");
    }
}

/// Mark of Tyranny's area bonus is Forever's: the reference keeps the row's 620.
#[test]
fn the_reference_keeps_mark_of_tyrannys_health() {
    let request = with_areas(wearing(SHAMAN, 13966), &["AreaTypeStrongholdsCities"]);
    let reference = prepared_with(&request, Rules::GoReference);
    assert!(gain(&reference, 13966).contains("\"Health\": 620.000"));
}

/// Second Wind: 63 mana a second for 10 sec, 126 in Mountainous areas, and the use waits for as
/// much missing mana as it restores.
#[test]
fn second_wind_doubles_in_mountainous_areas() {
    let plain = wearing(SHAMAN, 11819);
    let wind = |prepared: &Value| {
        let effect = effect(prepared, "second_wind", "item_id", json!(11819));
        (
            effect["mana"].as_f64().unwrap(),
            effect["min_deficit"].as_f64().unwrap(),
        )
    };
    assert_eq!(wind(&prepared(&plain)), (63.0, 630.0));
    assert_eq!(
        wind(&prepared(&with_areas(
            plain.clone(),
            &["AreaTypeMountainous"]
        ))),
        (126.0, 1260.0)
    );
    assert_eq!(
        wind(&prepared(&with_areas(plain, &["AreaTypeSwamp"]))),
        (63.0, 630.0)
    );
}

/// Sanctified Orb: 340 mana, 680 in Wasteland and in Haunted areas.
#[test]
fn sanctified_orb_doubles_in_wasteland_and_haunted_areas() {
    let plain = wearing(PALADIN, 20512);
    let mana = |prepared: &Value| {
        let effect = effect(prepared, "energize_on_use", "item_id", json!(20512));
        (
            effect["average"].as_f64().unwrap(),
            effect["whole"].as_f64().unwrap(),
        )
    };
    assert_eq!(mana(&prepared(&plain)), (340.0, 361.25));
    for area in ["AreaTypeWasteland", "AreaTypeHaunted"] {
        assert_eq!(
            mana(&prepared(&with_areas(plain.clone(), &[area]))),
            (680.0, 722.5),
            "{area}"
        );
    }
    assert_eq!(
        mana(&prepared(&with_areas(
            plain,
            &["AreaTypeStrongholdsCities"]
        ))),
        (340.0, 361.25)
    );
}

/// Briarwood Reed: 15 spell damage and healing, 30 in a Swamp area (Spell 1318327, the client's
/// second equip spell of 15, requires area group 9162).
#[test]
fn briarwood_reed_doubles_in_swamp_areas() {
    let plain = wearing(SHAMAN, 12930);
    let without = prepared(&request(SHAMAN));
    let base = prepared(&plain);
    let swamp = prepared(&with_areas(plain.clone(), &["AreaTypeSwamp"]));
    let desert = prepared(&with_areas(plain, &["AreaTypeDesert"]));
    for name in ["SpellDamage", "HealingPower"] {
        assert_eq!(stat(&base, name) - stat(&without, name), 15.0, "{name}");
        assert_eq!(stat(&swamp, name) - stat(&without, name), 30.0, "{name}");
        assert_eq!(stat(&desert, name), stat(&base, name), "{name}");
    }
}

/// The Lion Horn of Stormwind's armor proc, 5% when struck, 10% in Strongholds and Cities.
#[test]
fn the_lion_horn_doubles_in_strongholds_and_cities() {
    let plain = wearing(PALADIN, 14557);
    let chance = |prepared: &Value| {
        effect(
            prepared,
            "spell_data_stat_proc",
            "trigger_aura",
            json!("The Lion Horn of Stormwind"),
        )["proc_chance"]
            .as_f64()
            .unwrap()
    };
    assert_eq!(chance(&prepared(&plain)), 0.05);
    assert_eq!(
        chance(&prepared(&with_areas(
            plain,
            &["AreaTypeStrongholdsCities"]
        ))),
        0.1
    );
}
