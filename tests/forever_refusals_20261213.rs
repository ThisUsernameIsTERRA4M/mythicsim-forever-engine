//! Forever gear that refused real players' sims on 11 and 12 December 2026, beside the items of
//! `forever_refusals_20261212.rs`. Each item row is the item's Wowhead Forever tooltip, read by
//! `tools/rust_client_items.py add`, checked against the client's Item row (1.60.1.71346):
//!
//! - Yjn'raathma, Sword of the Still Wind (278224), three Subtlety Rogue Quick Sims: a sword of
//!   86 to 160 at 2.60, 10 Agility and 8 Stamina, and a chance on hit with no stated rate
//!   (ItemEffect 236126, trigger type 2) of 84 Frost (1306933). Its "In Snowy areas" Fire has no
//!   client row and no fight here is in one.
//! - Secare'alas, Edge of Shattering Skies (278461), two Subtlety Rogue Quick Sims: a dagger of 53
//!   to 98 at 1.60, 8 Stamina and 1% hit, and a chance on hit with no stated rate (ItemEffect
//!   236225) of Skyshatter (1307696), 51 to 71 Nature, three times as much against Dragonkin.
//! - Seed of Eternity (278208), two Warriors: a trinket with 10 Stamina and 10 Defense. Its use
//!   (1308118) raises only the healing the wearer receives and is left out.
//! - Venomclasp Gauntlets (278938), a Retribution Paladin: plate hands with 1% crit, 31 healing
//!   and 10 damage. Its poison removal on a heal is left out.
//! - Leggings of Borrowed Flesh (278436), an Enhancement Shaman: mail legs with 1% crit.
//! - Totem of The Undergrove (278440), three Enhancement Shaman Droptimizers: a totem with no
//!   stats. Its Stormstrike cooldown on Shocks against Undead is a dummy aura (1307208) with no
//!   spell class mask, and is left out.
//!
//! And Spirit of Eskhandar's two-piece (Humanoid Slaying 30, 1298478: auras 102 and 131 of 30 on
//! creature type mask 64), which refused two Best Gear runs against a Humanoid target with "mob
//! type bonus stats for MobTypeHumanoid are unsupported": it is now 30 attack power, melee and
//! ranged, when every target is a Humanoid, and nothing against any other type.

use forever_engine::{
    check_prepared, contracts::prepared_v2::PreparedV2, prepare_json_with, simulate_prepared, Rules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const YJNRAATHMA_ROGUE: &str = "fixtures/forever-gaps/subtlety-rogue-yjnraathma.request.json";
const SECAREALAS_ROGUE: &str = "fixtures/forever-gaps/subtlety-rogue-secare-alas.request.json";
const SEED_WARRIOR: &str = "fixtures/forever-gaps/dps-warrior-seed-of-eternity.request.json";
const VENOMCLASP_PALADIN: &str =
    "fixtures/forever-gaps/retribution-paladin-venomclasp-gauntlets.request.json";
const LEGGINGS_SHAMAN: &str =
    "fixtures/forever-gaps/enhancement-shaman-leggings-of-borrowed-flesh.request.json";
const TOTEM_SHAMAN: &str =
    "fixtures/forever-gaps/enhancement-shaman-totem-of-the-undergrove.request.json";
const ESKHANDAR_WARRIOR: &str =
    "fixtures/forever-gaps/dps-warrior-spirit-of-eskhandar.request.json";

const YJNRAATHMA: i64 = 278224;
const SECAREALAS: i64 = 278461;
const SEED_OF_ETERNITY: i64 = 278208;
const VENOMCLASP_GAUNTLETS: i64 = 278938;
const LEGGINGS_OF_BORROWED_FLESH: i64 = 278436;
const TOTEM_OF_THE_UNDERGROVE: i64 = 278440;

const YJNRAATHMA_HIT: i64 = 1306933;
const SKYSHATTER: i64 = 1307696;
/// The spells of the effects left out: Seed of Eternity's use, Venomclasp Cleansing and the
/// spell it triggers, and Totem of The Undergrove's dummy aura.
const LEFT_OUT_SPELLS: [i64; 4] = [1308118, 1308911, 1308910, 1307208];
const ESKHANDAR_TWO_PIECE: &str = "Spirit of Eskhandar 2P";

fn request(fixture: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    let mut request: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    request["simOptions"]["iterations"] = json!(20);
    request
}

fn items(request: &mut Value) -> &mut Vec<Value> {
    request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap()
}

/// A fixture's request with the slot that holds `id` emptied.
fn without(fixture: &str, id: i64) -> Value {
    let mut request = request(fixture);
    let slot = items(&mut request)
        .iter_mut()
        .find(|item| item["id"] == id)
        .unwrap_or_else(|| panic!("{fixture} wears no {id}"));
    *slot = json!({});
    request
}

fn against(mut request: Value, mob_type: &str) -> Value {
    for target in request["encounter"]["targets"].as_array_mut().unwrap() {
        target["mobType"] = json!(mob_type);
    }
    request
}

fn prepared(request: &Value) -> Value {
    prepare_json_with(request.to_string().as_bytes(), "rust", Rules::Forever)
        .unwrap_or_else(|err| panic!("{err}"))
}

fn simulate(value: &Value) -> Value {
    let prepared: PreparedV2 = serde_json::from_value(value.clone()).unwrap();
    check_prepared(&prepared).unwrap_or_else(|err| panic!("{err:?}"));
    let result = simulate_prepared(&prepared).unwrap().result;
    let player = result["raidMetrics"]["parties"][0]["players"][0].clone();
    assert!(player["dps"]["avg"].as_f64().unwrap_or(0.0) > 0.0);
    player
}

fn stat(prepared: &Value, name: &str) -> f64 {
    prepared["player"]["stats"][name].as_f64().unwrap_or(0.0)
}

fn added(with: &Value, without: &Value, name: &str) -> f64 {
    stat(with, name) - stat(without, name)
}

/// Whether a prepared character or a result names this spell id anywhere.
fn names_spell(value: &Value, spell: i64) -> bool {
    value.to_string().contains(&spell.to_string())
}

/// The damage a result's player dealt with this spell, over every iteration.
fn spell_damage(player: &Value, spell: i64) -> f64 {
    player["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|action| action["id"]["spellId"] == spell)
        .flat_map(|action| action["targets"].as_array().unwrap())
        .map(|target| target["damage"].as_f64().unwrap_or(0.0))
        .sum()
}

fn spell_multiplier(prepared: &Value, spell: i64) -> f64 {
    prepared["player"]["spells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["action_id"]["spell_id"] == spell)
        .unwrap_or_else(|| panic!("{spell} is prepared"))["damage_multiplier"]
        .as_f64()
        .unwrap()
}

fn mob_type_bonus<'a>(prepared: &'a Value, aura: &str) -> Option<&'a Value> {
    prepared["effects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|effect| effect["kind"] == "mob_type_bonus" && effect["aura"] == aura)
}

#[test]
fn every_refused_character_now_prepares_and_runs() {
    for fixture in [
        YJNRAATHMA_ROGUE,
        SECAREALAS_ROGUE,
        SEED_WARRIOR,
        VENOMCLASP_PALADIN,
        LEGGINGS_SHAMAN,
        TOTEM_SHAMAN,
        ESKHANDAR_WARRIOR,
    ] {
        let prepared = prepared(&request(fixture));
        let player = simulate(&prepared);
        for spell in LEFT_OUT_SPELLS {
            assert!(!names_spell(&prepared, spell), "{fixture}: {spell}");
            assert!(!names_spell(&player, spell), "{fixture}: {spell}");
        }
    }
}

/// The sword's 7 Agility (10 until the item pass of 14 December 2026) and its Frost hit, dealt
/// off the Rogue's hits.
#[test]
fn yjnraathma_strikes_with_frost() {
    let with = prepared(&request(YJNRAATHMA_ROGUE));
    let bare = prepared(&without(YJNRAATHMA_ROGUE, YJNRAATHMA));
    // 7 Agility, raised by the fixture's Blessing of Kings.
    let agility = added(&with, &bare, "Agility");
    assert!((7.0..=8.0).contains(&agility), "{agility}");
    assert!(names_spell(&with, YJNRAATHMA_HIT));
    assert!(!names_spell(&bare, YJNRAATHMA_HIT));
    let player = simulate(&with);
    assert!(spell_damage(&player, YJNRAATHMA_HIT) > 0.0);
}

/// The dagger's 1.3% hit (1% until the item pass of 14 December 2026) and Skyshatter, three
/// times as much against Dragonkin alone.
#[test]
fn secarealas_casts_skyshatter_tripled_against_dragonkin() {
    let with = prepared(&request(SECAREALAS_ROGUE));
    let bare = prepared(&without(SECAREALAS_ROGUE, SECAREALAS));
    assert_eq!(added(&with, &bare, "MeleeHitRating"), 13.0);
    let player = simulate(&with);
    assert!(spell_damage(&player, SKYSHATTER) > 0.0);
    let dragonkin = prepared(&against(request(SECAREALAS_ROGUE), "MobTypeDragonkin"));
    let humanoid = prepared(&against(request(SECAREALAS_ROGUE), "MobTypeHumanoid"));
    assert_eq!(
        spell_multiplier(&dragonkin, SKYSHATTER),
        3.0 * spell_multiplier(&humanoid, SKYSHATTER)
    );
    simulate(&dragonkin);
}

#[test]
fn seed_of_eternity_gives_stamina_and_defense() {
    let with = prepared(&request(SEED_WARRIOR));
    let bare = prepared(&without(SEED_WARRIOR, SEED_OF_ETERNITY));
    assert_eq!(added(&with, &bare, "DefenseRating"), 10.0);
    assert!(added(&with, &bare, "Stamina") >= 10.0);
}

#[test]
fn venomclasp_gauntlets_give_crit_healing_and_damage() {
    let with = prepared(&request(VENOMCLASP_PALADIN));
    let bare = prepared(&without(VENOMCLASP_PALADIN, VENOMCLASP_GAUNTLETS));
    assert_eq!(added(&with, &bare, "MeleeCritRating"), 14.0);
    // 33 and 11 at item level 68 since the item pass of 14 December 2026 (31 and 10 at 65).
    assert_eq!(added(&with, &bare, "HealingPower"), 33.0);
    assert!(added(&with, &bare, "SpellDamage") >= 11.0);
}

#[test]
fn leggings_of_borrowed_flesh_give_crit() {
    let with = prepared(&request(LEGGINGS_SHAMAN));
    let bare = prepared(&without(LEGGINGS_SHAMAN, LEGGINGS_OF_BORROWED_FLESH));
    assert_eq!(added(&with, &bare, "MeleeCritRating"), 14.0);
}

/// The totem adds nothing, against Undead too.
#[test]
fn totem_of_the_undergrove_is_worn_without_its_aura() {
    for fixture in [
        request(TOTEM_SHAMAN),
        against(request(TOTEM_SHAMAN), "MobTypeUndead"),
    ] {
        let with = prepared(&fixture);
        let mut bare = fixture.clone();
        for item in items(&mut bare) {
            if item["id"] == TOTEM_OF_THE_UNDERGROVE {
                *item = json!({});
            }
        }
        let bare = prepared(&bare);
        assert_eq!(with["player"]["stats"], bare["player"]["stats"]);
        simulate(&with);
    }
}

/// Spirit of Eskhandar's two-piece: 30 attack power, melee and ranged, against a Humanoid, and
/// no bonus against a Demon.
#[test]
fn spirit_of_eskhandar_adds_power_against_humanoids_alone() {
    let humanoid = prepared(&against(request(ESKHANDAR_WARRIOR), "MobTypeHumanoid"));
    let effect = mob_type_bonus(&humanoid, ESKHANDAR_TWO_PIECE).expect("the Humanoid bonus");
    assert_eq!(effect["attack_power"], 30.0);
    assert_eq!(effect["ranged_attack_power"], 30.0);
    assert_eq!(effect["spell_damage"], 0.0);
    let with = simulate(&humanoid)["dps"]["avg"].as_f64().unwrap();
    let demon = prepared(&against(request(ESKHANDAR_WARRIOR), "MobTypeDemon"));
    assert!(mob_type_bonus(&demon, ESKHANDAR_TWO_PIECE).is_none());
    // The same character with the bonus taken off deals less against the Humanoid.
    let mut bare = humanoid.clone();
    bare["effects"].as_array_mut().unwrap().retain(|effect| {
        effect["aura"] != ESKHANDAR_TWO_PIECE || effect["kind"] != "mob_type_bonus"
    });
    let without = simulate(&bare)["dps"]["avg"].as_f64().unwrap();
    assert!(with > without, "{with} <= {without}");
}
