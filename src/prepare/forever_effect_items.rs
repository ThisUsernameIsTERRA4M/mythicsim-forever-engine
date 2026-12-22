//! Item effects specific to Forever. Where the pinned store lacks spell rows,
//! `data/forever_client_spells.rs` restates them from the client and the item's tooltip.
//! Each uses the same shared constructor as a reference effect of its shape:
//!
//! - Serpentbane Crown (274609) is a damage on-use item (`NewSpellDataDamageOnUse`): its use
//!   casts Serpentbane's Fire hit and the 10 sec Fire damage over time it carries, on the item's
//!   own cooldowns (ItemEffect 234016: 5 min, and 10 sec on the shared category 1141).
//! - Bigger Rock on Bigger Stick (279480) and Rock on Stick (279852) are chance on hit weapons
//!   with no stated rate (ItemEffect trigger type 2), registered beside the reference's
//!   (`forever_items_generated::CHANCE_ON_HIT_ITEMS`) at the rate MythicSim assumes
//!   (`shared_items::CHANCE_ON_HIT_PPM`): a physical damage over time on the unit hit, whose
//!   ticks take no armor, as every physical tick here.
//! - Toofbreaker (286430) is a chance on hit weapon with no stated rate as well, registered the
//!   same way: a Physical hit of 42 on the unit hit, on the melee table. "Deals 2 times as much
//!   damage if the target is facing you": the hit is doubled for a character in front of the
//!   target or one the target swings at (`FACING_DAMAGE_ITEMS`).
//! - Pyromancer's Baton (286650) and Sword of Dismemberment (287005) are chance on hit weapons
//!   with no stated rate too, registered the same way: Ablaze, a Fire damage over time of 30
//!   every 3 sec for 9 sec on the unit hit, which rolls the magic hit as it goes on, as Flaming
//!   Incinerator's does; and Dismember, a Physical hit of 335 to 1005 on the melee table.
//! - Lightcrest Hammer (276419) is one more chance on hit weapon with no stated rate: Smite, a
//!   Holy hit of 105 on the magic table, doubled when every target is Undead
//!   (`CREATURE_TYPE_DAMAGE_ITEMS`).
//! - Wyr'raendor, the Rotcleaver (278217) is a chance on hit two-hand axe with no stated rate:
//!   Rotcleaver, a Nature hit of 105 to 147 on the magic table on the target and its nearest
//!   ally, tripled when every target is Undead or a Plant (`creatureFamilies`), at the rate
//!   public logs measured for it (`shared_items::MEASURED_CHANCE_ON_HIT_PPM`).
//! - Featherstorm Longbow (278219) is a chance on hit bow with no stated rate: Storm Shot, a
//!   Nature hit of 90 to 134 on the magic table, at the rate public logs measured for it
//!   (`shared_items::MEASURED_CHANCE_ON_HIT_PPM`).
//! - Hexcalibur (278661) is a chance on hit two-hand sword with no stated rate whose proc is a
//!   buff on the wearer: Hexcalibur (1308843), 50 damage to the magic schools and 50 healing for
//!   10 sec, which a proc while it is up starts again (no stacks), read from its row as the
//!   reference's buff procs are (`NewSpellDataAuraProc`).
//! - Sul'thraze the Lasher (9372) is a reference item whose chance on hit the reference's list
//!   leaves out ("deals damage and debuffs the target", docs/forever-chance-on-hit.md), so it sat
//!   in a fight with no effect. It is registered here at the same assumed rate: Rage of Sul'thraze,
//!   a Shadow hit of 95 to 223 on the magic table, and the Shadow Lash its row triggers on the
//!   unit hit, 159 Shadow 5 sec later (`TRIGGERED_DOT_ITEMS`). The row's attack power reduction on
//!   the target is not modelled.
//! - Jom-jom's Gabbar (274952) and Deadhead Blade (274271) are chance on hit daggers with no
//!   stated rate, registered the same way: Bolder'ok Boulder, a Physical hit of 98 on the ranged
//!   table, and Grass Killer, a Nature hit of 50 to 76 on the magic table. Grass Killer's "Deals 3
//!   times as much damage to Plants" applies when every target is a Plant: the client has no
//!   Plant creature type, so a request names it as a creature family (`creatureFamilies`,
//!   `CreatureFamilyPlant`). Brush Cutter (274265), a one-hand axe, carries the same Grass Killer
//!   (ItemEffect 233726) and is registered beside the blade.
//!   Weed Whacker (274270), a two-hand axe, carries a Grass Killer row of its own (1293568,
//!   ItemEffect 233728) of 100 to 152, registered the same way.
//! - Yjn'raathma, Sword of the Still Wind (278224) and Secare'alas, Edge of Shattering Skies
//!   (278461) are chance on hit weapons with no stated rate too, registered the same way: a Frost
//!   hit of 84 (1306933), whose "In Snowy areas" Fire no row carries and no fight here meets, and
//!   Skyshatter (1307696), a Nature hit of 51 to 71, both on the magic table. Skyshatter is
//!   tripled when every target is Dragonkin (`CREATURE_TYPE_DAMAGE_ITEMS`); "Winged" is no
//!   creature type.
//! - Dreadfrost Saber (274603) is a spell data damage proc (`NewSpellDataDamageProc`), as Fiery
//!   Plate Gauntlets' "Adds 4 fire damage to your weapon attack" is in the reference: its equip
//!   aura (1294939) hears the wearer's landed main hand melee hits and casts a Frost hit of 1
//!   (1294940) on the unit hit, every time.
//! - Skullflame Shield (1168) keeps the reference Drain Life proc. Its second equip aura
//!   (18816) rolls independently at 2% on hits taken. Its Fire spell (18818) rolls 90 to 140
//!   damage on each nearby enemy. As for other area hits, the encounter groups the targets.
//! - Maw of Min'loth (274608) is one too, as Skullflame Shield's Drain Life (18815 casting 18817)
//!   is in the reference: its equip aura (1295064) hears the melee hits the wearer takes and, 10%
//!   of the time and at most once in 3 sec, casts a Physical leech of 40 (1295065) on the
//!   attacker. Only a character who tanks the target is struck.
//! - Bolt's Charged Eyeball (280032) is one too: its equip aura (1311505) hears every hit and
//!   tick of damage the wearer deals and, 15% of the time and at most once in 3 sec, casts
//!   Grounded Electroshock (1315996), a Nature hit of 60 on the magic table, on the unit the
//!   damage landed on. The tooltip's "to you or your current target" has no row of its own: the
//!   hit's one effect aims at the unit the proc names, and no row states a hit on the wearer or a
//!   chance of one, so the wearer is never hit. "Deals 3 times as much damage to Dinosaurs" applies
//!   when every target is a Dinosaur, a creature family (`CreatureFamilyDinosaur`): no creature
//!   type is one.
//! - Soulrip Staff (278229) is one too, in the shape of Farraki Kris's: its equip aura (1307315,
//!   ProcChance 100, a 1 sec proc recovery) hears the harmful spells the wearer casts and casts
//!   Soulrip (1307288), a Shadow hit of 82 to 114 on the magic table, on the target. The hit is
//!   tripled when every target is Undead (`CREATURE_TYPE_DAMAGE_ITEMS`); its drain of 98 mana
//!   takes nothing from a target with no mana bar.
//! - Heart of the Primeval (274615) is a stat on-use trinket (`NewSimpleStatActive`), as Talisman
//!   of Ephemeral Power is in the reference: its client row carries the use as an item effect
//!   (19 spell damage and healing for 30 sec, on the use spell's own cooldowns), which the shared
//!   constructor reads (`ON_USE_STAT_ITEMS`).
//! - Lucky Shovelnose Tuft (280060) and Flamebreak Talisman (280071) are stat on-use trinkets the
//!   same way: 5% Dodge (60 Dodge rating) for 15 sec, a survival cooldown, and 33 Agility for 30
//!   sec, each on a 5 minute cooldown. The talisman's "If there is an elemental nearby, gain an
//!   additional 33" is granted when every target is an Elemental (`ON_USE_STAT_VERSUS_ITEMS`).
//!
//! Some items' bonuses hold only against some enemies or in some areas, which the request's
//! encounter states: its targets' creature type (`mobType`) and creature families
//! (`creatureFamilies`, a Rust-only field for the kinds of enemy the client's creature types lack:
//! Orc, Ogre, Troll, Dwarf, Naga, Satyr, Aquatic, Dinosaur and Plant), and its `areaTypes`. Each
//! holds when every target is of a kind it names, as a fight's targets are copies of one, or when
//! the fight is in an area it names. A request that names neither prepares exactly as before:
//!
//! - Damage against a kind (`CREATURE_TYPE_DAMAGE_ITEMS`, `ON_USE_VERSUS_ITEMS`): Heart of
//!   Wyrmthalak 3 times against Orcs, Darkmoon Card: Maelstrom twice against Aquatic enemies,
//!   Highborne Research Tablet twice against Naga and Satyrs, Bolt's Charged Eyeball 3 times
//!   against Dinosaurs, and Everlook Pathcarver and Smokey's Lighter twice against Plants.
//! - Hand of Justice's extra attack 3 times as likely against Dwarves
//!   (`HAND_OF_JUSTICE_VERSUS`).
//! - Blackhand's Breadth's use, a mark of 5% more crit chance against the target for 20 sec,
//!   doubled against Orcs and Ogres (`BLACKHANDS_BREADTH`).
//! - Counterattack Lodestone's 30 attack power against Mechanical targets, a creature type bonus
//!   row (`data/forever-live-item-bonuses.jsonl`).
//! - Area bonuses the pinned rows do not carry (`FOREVER_AREA_BONUSES`): Second Wind's and
//!   Sanctified Orb's mana and Mark of Tyranny's health. Briarwood Reed's Swamp bonus is the live
//!   row's area stats, as Jewel of the Guard Captain's Forest one is.
//!
//! Two more items carry an equip effect that acts only when the wearer is struck or blocks, which
//! `forever_tank_procs` models with the Krol'dok Battlegear bonuses that act the same way: Zealot
//! Plate (274651) and Girdle of Extracted Answers (276742). Each is a plain item on a character the
//! effect cannot reach.
//!
//! Spiderchitin Wrap (280016) and Matriarch's Prowlers (286616) raise the Feral Combat skill a
//! Druid's forms attack with (`FERAL_COMBAT_SKILL_ITEMS`).
//!
//! Fingerbreaker Stamp (276743) has nothing registered: "Equip: Increases Strength by 38 while
//! affected by a Bleed." (ItemEffect 237304, Fingerbreaker Stamp 1314784, a periodic dummy aura
//! (226) of 38 every 1000 ms, SpellEffect 1346731) acts only while the wearer bleeds, and nothing
//! in a fight here bleeds the wearer: a target only swings (preparation refuses a target with an
//! AI, `target.rs`) and the wearer's own side casts no bleed on the wearer. The stamp is worn with
//! its 6 Defense alone, exactly, as a struck effect is on a character no target attacks.

use crate::contracts::prepared_v2::ActionId;

use super::character::{cooldown_type, MajorCooldown};
use super::env::Environment;
use super::forever_items::Registration;
use super::resolve_spell;
use super::shared_items::{
    expand_variants, spell_data_proc_damage_spell, ItemVariant, ProcKind, SpellDataProc,
};
use super::sim::{Cooldown, MILLISECOND};
use super::spelldata::{must_find, Spell};

/// A use that deals its spell row's damage to the target, on the item's own cooldowns.
pub(crate) struct OnUseDamageItem {
    pub(crate) item_id: i32,
    /// The spell the use casts.
    pub(crate) spell_id: i32,
    /// ItemEffect `CoolDownMSec`.
    cooldown_ms: i64,
    /// ItemEffect `SpellCategoryID` and `CategoryCoolDownMSec`.
    category: i32,
    category_cooldown_ms: i64,
    /// The creature types the use deals `multiplier` times its damage to, by the request's name,
    /// as the tooltip states it.
    pub(crate) creature_types: &'static [&'static str],
    pub(crate) multiplier: f64,
}

/// The damage on-use items.
pub(crate) const ON_USE_DAMAGE_ITEMS: [OnUseDamageItem; 1] = [OnUseDamageItem {
    // "Inflicts 2 times as much damage to Beast and Serpentine targets." A Serpentine target is
    // no creature type a request names, so only a Beast takes it.
    item_id: 274609,
    spell_id: 1295039,
    cooldown_ms: 300_000,
    category: 1141,
    category_cooldown_ms: 10_000,
    creature_types: &["MobTypeBeast"],
    multiplier: 2.0,
}];

/// The chance on hit weapons, as `forever_items_generated::CHANCE_ON_HIT_ITEMS` lists the
/// reference's: the damage row is its own trigger.
pub(crate) const CHANCE_ON_HIT_ITEMS: &[Registration] = &[
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 16603,
            is_weapon_proc: true,
            trigger_spell_id: 16603,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 12621,
            item_name: "Demonfork",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1306816,
            is_weapon_proc: true,
            trigger_spell_id: 1306816,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 279480,
            item_name: "Bigger Rock on Bigger Stick",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1309967,
            is_weapon_proc: true,
            trigger_spell_id: 1309967,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 279852,
            item_name: "Rock on Stick",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1320269,
            is_weapon_proc: true,
            trigger_spell_id: 1320269,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 286430,
            item_name: "Toofbreaker",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1308463,
            is_weapon_proc: true,
            trigger_spell_id: 1308463,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 280207,
            item_name: "Amalgamation Splitter",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1320925,
            is_weapon_proc: true,
            trigger_spell_id: 1320925,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 286650,
            item_name: "Pyromancer's Baton",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1324687,
            is_weapon_proc: true,
            trigger_spell_id: 1324687,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 287005,
            item_name: "Sword of Dismemberment",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1299631,
            is_weapon_proc: true,
            trigger_spell_id: 1299631,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 276419,
            item_name: "Lightcrest Hammer",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1306622,
            is_weapon_proc: true,
            trigger_spell_id: 1306622,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 278217,
            item_name: "Wyr'raendor, the Rotcleaver",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1306765,
            is_weapon_proc: true,
            trigger_spell_id: 1306765,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 278219,
            item_name: "Featherstorm Longbow",
        }],
    ),
    Registration::Proc(
        ProcKind::Aura,
        SpellDataProc {
            buff_spell_id: 1308843,
            is_weapon_proc: true,
            trigger_spell_id: 1308843,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 278661,
            item_name: "Hexcalibur",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1294430,
            is_weapon_proc: true,
            trigger_spell_id: 1294430,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 9372,
            item_name: "Sul'thraze the Lasher",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1295736,
            is_weapon_proc: true,
            trigger_spell_id: 1295736,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 274952,
            item_name: "Jom-jom's Gabbar",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1293518,
            is_weapon_proc: true,
            trigger_spell_id: 1293518,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[
            ItemVariant {
                item_id: 274271,
                item_name: "Deadhead Blade",
            },
            ItemVariant {
                item_id: 274265,
                item_name: "Brush Cutter",
            },
        ],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1293568,
            is_weapon_proc: true,
            trigger_spell_id: 1293568,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 274270,
            item_name: "Weed Whacker",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1306933,
            is_weapon_proc: true,
            trigger_spell_id: 1306933,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 278224,
            item_name: "Yjn'raathma, Sword of the Still Wind",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            buff_spell_id: 1307696,
            is_weapon_proc: true,
            trigger_spell_id: 1307696,
            rateless: true,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 278461,
            item_name: "Secare'alas, Edge of Shattering Skies",
        }],
    ),
];

/// A chance on hit whose damage row triggers a damage over time of its own on the unit it lands
/// on (a Trigger Spell effect, type 64, aimed at the target), which the damage spell carries as
/// its dot: it goes on only where the hit landed, as the row's effects apply only then.
pub(crate) struct TriggeredDotItem {
    pub(crate) item_id: i32,
    /// The row the chance on hit casts.
    pub(crate) spell_id: i32,
    /// The row its Trigger Spell effect casts on the unit hit.
    pub(crate) dot_spell_id: i32,
}

/// The chance on hit items whose hit triggers a damage over time.
pub(crate) const TRIGGERED_DOT_ITEMS: [TriggeredDotItem; 1] = [TriggeredDotItem {
    // Sul'thraze the Lasher: "Lash the enemy with the rage of Sul'thraze, reducing their attack
    // power by 180 for 15 sec and dealing 95 to 223 Shadow damage. After 5 sec, the target
    // suffers an additional 159 Shadow damage. This additional Shadow damage deals 2 times as
    // much damage to Trolls." (Wowhead's Forever tooltip.) ItemEffect 98585 is a chance on hit
    // (trigger type 2) of Rage of Sul'thraze (1294430) with no rate and no cooldown. Its
    // SpellEffect 1315784 triggers Shadow Lash (1294431), whose SpellEffect 1315785 is a periodic
    // damage aura of 159 every 5000 ms for 5 sec: one tick, 5 sec after the hit. Shadow Lash
    // always hits (Attributes_3 0x40000) and its tick can crit (Attributes_8 0x200). Its Dummy of
    // 2 against Trolls (SpellEffect 1315810) names no creature type a request can, as a Troll is
    // a Humanoid, so it never applies here. The attack power reduction (SpellEffects 1315782 and
    // 1315783, -180 melee and ranged on the target for 15 sec) only changes the target's swings,
    // which the runtime's damage proc carries no debuff for; it is not modelled.
    item_id: 9372,
    spell_id: 1294430,
    dot_spell_id: 1294431,
}];

/// The damage over time row a chance on hit item's hit triggers, if it is one of these.
pub(crate) fn triggered_dot(item: i32, spell_id: i32) -> Option<&'static Spell> {
    TRIGGERED_DOT_ITEMS
        .iter()
        .find(|triggered| triggered.item_id == item && triggered.spell_id == spell_id)
        .map(|triggered| must_find(triggered.dot_spell_id))
}

/// A chance on hit whose hit deals `multiplier` times its damage to a target that faces the
/// wearer, as the tooltip states it.
pub(crate) struct FacingDamageItem {
    pub(crate) item_id: i32,
    /// The spell the chance on hit casts.
    pub(crate) spell_id: i32,
    pub(crate) multiplier: f64,
}

/// The chance on hit items that deal more to a target facing the wearer.
pub(crate) const FACING_DAMAGE_ITEMS: [FacingDamageItem; 2] = [
    FacingDamageItem {
        // Split's second aura (1336981) triples all five ticks when applied from the front.
        item_id: 280207,
        spell_id: 1308463,
        multiplier: 3.0,
    },
    FacingDamageItem {
        // Toofbreak (1320269): "Deals 2 times as much damage if the target is facing you." The 2 is
        // the row's second effect (SpellEffect 1354775, a dummy with base points 2), which the server
        // applies.
        item_id: 286430,
        spell_id: 1320269,
        multiplier: 2.0,
    },
];

/// After a chance on hit item registered its spell: a hit that deals more to a target facing the
/// wearer takes its multiplier as the spell's damage multiplier when the target faces the
/// character for the whole fight. That is a character in front of the target (the request's
/// `inFrontOfTarget`, which Backstab, Shred and Ambush read) or one a target swings at, since a
/// target faces its tank. A character behind the target deals the row's own amount.
pub(crate) fn apply_facing_damage(env: &mut Environment, item: i32) {
    let Some(facing) = FACING_DAMAGE_ITEMS
        .iter()
        .find(|facing| facing.item_id == item)
    else {
        return;
    };
    let unit = env.player;
    if !(env.sim.unit(unit).pseudo_stats.in_front_of_target || env.tanking()) {
        return;
    }
    let spell = env
        .sim
        .get_spell(unit, &ActionId::spell(facing.spell_id))
        .expect("the chance on hit registered its spell");
    env.sim.spell_mut(spell).damage_multiplier *= facing.multiplier;
}

/// A chance on hit whose hit deals `multiplier` times its damage to some creature types or
/// families, as the tooltip states it.
pub(crate) struct CreatureTypeDamageItem {
    pub(crate) item_id: i32,
    /// The spell the chance on hit casts.
    pub(crate) spell_id: i32,
    /// The creature types and families, by the request's names (`MobType` and `CreatureFamily`).
    pub(crate) creature_types: &'static [&'static str],
    pub(crate) multiplier: f64,
}

/// Whether the target is of one of these kinds: its creature type (`mobType`) or one of its
/// creature families (`creatureFamilies`), by the request's names.
pub(crate) fn target_is(unit: &super::sim::Unit, kinds: &[&str]) -> bool {
    kinds.contains(&unit.mob_type.as_str())
        || unit
            .creature_families
            .iter()
            .any(|family| kinds.contains(&family.as_str()))
}

/// Whether every target of the encounter is of one of these kinds ([`target_is`]): a fight's
/// targets are copies of one, so a bonus against a kind holds on all of them or none.
pub(crate) fn every_target_is(env: &Environment, kinds: &[&str]) -> bool {
    env.encounter
        .targets
        .iter()
        .all(|&target| target_is(env.sim.unit(target), kinds))
}

/// The procs and chance on hit items that deal more to some creature types or families.
pub(crate) const CREATURE_TYPE_DAMAGE_ITEMS: [CreatureTypeDamageItem; 14] = [
    CreatureTypeDamageItem {
        // Lightcrest Hammer's Smite (1299631): "Deals 2 times as much damage to Undead." The 2 is
        // the row's second effect (SpellEffect 1323966, a dummy with base points 2), which the
        // server applies.
        item_id: 276419,
        spell_id: 1299631,
        creature_types: &["MobTypeUndead"],
        multiplier: 2.0,
    },
    CreatureTypeDamageItem {
        // Drakefang Butcher's Rend (14118): "Wounds the target causing them to bleed for 161
        // damage over 7 sec. Deals 2 times as much damage to Dragonkin." (Wowhead's Forever
        // tooltip, 16 November 2026). The 2 is the row's second effect in the Forever client
        // (SpellEffect 1324263, a dummy with base points 2, client 1.60.1.70938); it doubles
        // the bleed's ticks.
        item_id: 12463,
        spell_id: 14118,
        creature_types: &["MobTypeDragonkin"],
        multiplier: 2.0,
    },
    CreatureTypeDamageItem {
        // Eater of the Dead's Corpse Eater (1299869): "Deals 3 times as much damage to Undead."
        // (Wowhead's Forever tooltip, 27 November 2026). The 3 is the row's second effect
        // (SpellEffect 1324280, a dummy with base points 3, client 1.60.1.71139). The reference
        // registers the chance on hit itself (`forever_items_generated::ITEMS`).
        item_id: 10805,
        spell_id: 1299869,
        creature_types: &["MobTypeUndead"],
        multiplier: 3.0,
    },
    CreatureTypeDamageItem {
        // X'caliboar's Holy Cleaver (1293787): "Deals 3 times as much damage to Undead and
        // Swine." The 3 is the row's second effect (SpellEffect 1314769, a dummy with base points
        // 3, client 1.60.1.71139). The client has no Swine creature type and a request can name
        // none, so only Undead is read.
        item_id: 10758,
        spell_id: 1293787,
        creature_types: &["MobTypeUndead"],
        multiplier: 3.0,
    },
    CreatureTypeDamageItem {
        // Soulrip Staff's Soulrip (1307288): "Deals 3 times as much damage to Undead." The 3 is
        // the row's second effect (SpellEffect 1335209, a dummy with base points 3, client
        // 1.60.1.71346). The staff's equip aura casts it (`EQUIP_DAMAGE_PROC_ITEMS`).
        item_id: 278229,
        spell_id: 1307288,
        creature_types: &["MobTypeUndead"],
        multiplier: 3.0,
    },
    CreatureTypeDamageItem {
        // Secare'alas, Edge of Shattering Skies' Skyshatter (1307696): "Deals 3 times as much
        // damage to Dragonkin and Winged enemies." The 3 is the row's second effect (SpellEffect
        // 1335901, a dummy with base points 3, client 1.60.1.71309). "Winged" is no creature type
        // a request can name, so only Dragonkin is read.
        item_id: 278461,
        spell_id: 1307696,
        creature_types: &["MobTypeDragonkin"],
        multiplier: 3.0,
    },
    CreatureTypeDamageItem {
        // Wyr'raendor, the Rotcleaver's Rotcleaver (1306622): "Deals 3 times as much damage to
        // Plants and Undead." The 3 is the row's second effect (SpellEffect 1334090, a dummy with
        // base points 3, client 1.60.1.71346). The client has no Plant creature type, so a Plant
        // is a creature family.
        item_id: 278217,
        spell_id: 1306622,
        creature_types: &["MobTypeUndead", "CreatureFamilyPlant"],
        multiplier: 3.0,
    },
    CreatureTypeDamageItem {
        // Deadhead Blade's Grass Killer (1293518): "Deals 3 times as much damage to Plants." The 3
        // is the row's second effect (SpellEffect 1314223, a dummy with base points 3, client
        // 1.60.1.70938, `src/data/forever_client_spells.rs`).
        item_id: 274271,
        spell_id: 1293518,
        creature_types: &["CreatureFamilyPlant"],
        multiplier: 3.0,
    },
    CreatureTypeDamageItem {
        // Brush Cutter carries the blade's Grass Killer (ItemEffect 233726).
        item_id: 274265,
        spell_id: 1293518,
        creature_types: &["CreatureFamilyPlant"],
        multiplier: 3.0,
    },
    CreatureTypeDamageItem {
        // Weed Whacker's Grass Killer (1293568): the same dummy of 3 (SpellEffect 1314321).
        item_id: 274270,
        spell_id: 1293568,
        creature_types: &["CreatureFamilyPlant"],
        multiplier: 3.0,
    },
    CreatureTypeDamageItem {
        // Heart of Wyrmthalak's Flame Lash (27655): "Melee and Ranged attacks have a chance to
        // deal 112 to 168 Fire damage. Deals 3 times as much damage to Orcs." (Wowhead's Forever
        // tooltip, 17 December 2026). The client's description reads "Deals $s2 times as much
        // damage to Orcs" (Spell 27656, client 1.60.1.71427), and $s2 is the equip spell's second
        // effect, SpellEffect 1351927 with base points 3. The hand-written proc
        // (`classic_items::heart_of_wyrmthalak`) casts 27655.
        item_id: 22321,
        spell_id: 27655,
        creature_types: &["CreatureFamilyOrc"],
        multiplier: 3.0,
    },
    CreatureTypeDamageItem {
        // Darkmoon Card: Maelstrom's Lightning Strike (23687): "Chance to strike your melee target
        // with lightning for 200 to 300 Nature damage. Deals 2 times as much damage to Aquatic
        // enemies." (Wowhead's Forever tooltip, 17 December 2026). The client's description reads
        // "Deals $s2 times" (Spell 23686, client 1.60.1.71427); the pinned row of 23686 has one
        // effect, so the 2 is the tooltip's rendering of the live row's $s2.
        item_id: 19289,
        spell_id: 23687,
        creature_types: &["CreatureFamilyAquatic"],
        multiplier: 2.0,
    },
    CreatureTypeDamageItem {
        // Highborne Research Tablet's Ancient Power (1265634): "Chance on hit to deal 69 to 81
        // Arcane damage. Deals 2 times as much damage to Naga and Satyrs." (Wowhead's Forever
        // tooltip, 17 December 2026). The client's description reads "Deals $s1 times" (Spell
        // 1318159, client 1.60.1.71427), the equip spell's first effect, SpellEffect 1351486 with
        // base points 2.
        item_id: 260205,
        spell_id: 1265634,
        creature_types: &["CreatureFamilyNaga", "CreatureFamilySatyr"],
        multiplier: 2.0,
    },
    CreatureTypeDamageItem {
        // Bolt's Charged Eyeball's Grounded Electroshock (1315996): "Deals 3 times as much damage
        // to Dinosaurs." The 3 is its equip spell's second effect (SpellEffect 1351835, a dummy
        // with base points 3, `src/data/forever_client_spells.rs`). The equip aura casts it
        // (`EQUIP_DAMAGE_PROC_ITEMS`).
        item_id: 280032,
        spell_id: 1315996,
        creature_types: &["CreatureFamilyDinosaur"],
        multiplier: 3.0,
    },
];

/// The reference's damage on-use items that deal more to some creature families, with the
/// families and the multiplier, under Forever's rules (Serpentbane Crown's own is on its
/// [`OnUseDamageItem`]).
///
/// - Smokey's Lighter (13171): "Flick the lighter, dealing 210 Fire damage to all enemies in a
///   cone in front of you. Deals 2 times as much damage to Plants." (Wowhead's Forever tooltip, 17
///   December 2026). The 2 is the use spell's second effect (Spell 17283, SpellEffect 1351940 with
///   base points 2), the client description's `$s2`.
/// - Everlook Pathcarver (274759): "Deal 607 Physical damage split between up to 4 nearby enemies.
///   Deals 2 times as much damage to Plants." The 2 is the use spell's second effect (Spell
///   1295270, SpellEffect 1317763 with base points 2), the client description's `$s2`.
pub(crate) const ON_USE_VERSUS_ITEMS: [(i32, &[&str], f64); 2] = [
    (13171, &["CreatureFamilyPlant"], 2.0),
    (274759, &["CreatureFamilyPlant"], 2.0),
];

/// The kinds of target a damage on-use item deals more to and the multiplier, under Forever's
/// rules: a live client item's own ([`ON_USE_DAMAGE_ITEMS`]) or a reference item's
/// ([`ON_USE_VERSUS_ITEMS`]).
pub(crate) fn on_use_versus(item: i32) -> Option<(&'static [&'static str], f64)> {
    on_use_damage_item(item)
        .map(|use_| (use_.creature_types, use_.multiplier))
        .or_else(|| {
            ON_USE_VERSUS_ITEMS
                .iter()
                .find(|(id, _, _)| *id == item)
                .map(|(_, kinds, multiplier)| (*kinds, *multiplier))
        })
}

/// Hand of Justice (11815): "1% chance on Melee hit to gain 1 extra attack. Attacks against
/// Dwarves are 3 times as likely to activate this effect. (Proc chance: 3%, 2s cooldown)"
/// (Wowhead's Forever tooltip, 17 December 2026). The client's description reads "${$h/3}% chance
/// ... Attacks against Dwarves are $s2 times as likely" (Spell 15600, client 1.60.1.71427): the
/// row's chance, 3, holds the chance against Dwarves and a third of it the chance against any
/// other target, and $s2 is SpellEffect 1325832, a dummy with base points 3. Under Forever's rules
/// the extra attack is 3 times as likely when every target is a Dwarf.
pub(crate) const HAND_OF_JUSTICE_VERSUS: (&[&str], f64) = (&["CreatureFamilyDwarf"], 3.0);

/// Hand of Justice's chance of an extra attack: the reference's 1%, 3 times that against Dwarves
/// under Forever's rules ([`HAND_OF_JUSTICE_VERSUS`]).
pub(crate) fn hand_of_justice_chance(env: &Environment) -> f64 {
    let (kinds, multiplier) = HAND_OF_JUSTICE_VERSUS;
    if env.sim.rules == super::sim::Rules::Forever && every_target_is(env, kinds) {
        0.01 * multiplier
    } else {
        0.01
    }
}

/// The stat on-use items whose buff is larger against some creature types, by item, with the types
/// and the multiplier of the whole buff. Flamebreak Talisman (280071): "If there is an elemental
/// nearby, gain an additional 33." is SpellEffect 1348471, a second Agility aura of 33 beside the
/// first (1348442), which the server grants when an elemental is near ([`ON_USE_STAT_ITEMS`]). The
/// only enemies of a fight here are its targets, so it is granted when every target is an
/// Elemental: 66 Agility in all.
pub(crate) const ON_USE_STAT_VERSUS_ITEMS: [(i32, &[&str], f64); 1] =
    [(280071, &["MobTypeElemental"], 2.0)];

/// The multiplier of a stat on-use item's buff against the encounter's targets under Forever's
/// rules ([`ON_USE_STAT_VERSUS_ITEMS`]), 1 for any other item or target.
pub(crate) fn on_use_stat_versus(env: &Environment, item: i32) -> f64 {
    if env.sim.rules != super::sim::Rules::Forever {
        return 1.0;
    }
    ON_USE_STAT_VERSUS_ITEMS
        .iter()
        .find(|(id, kinds, _)| *id == item && every_target_is(env, kinds))
        .map_or(1.0, |(_, _, multiplier)| *multiplier)
}

/// Blackhand's Breadth (13965): "Use: Marks your target, increasing your Critical Strike chance
/// against them by 5% for 20 sec. This effect is doubled against Orcs and Ogres. (5 Min Cooldown)"
/// (Wowhead's Forever tooltip of the item and of Spell 1318944, 19 December 2026). The client
/// (wago.tools `product=wowf`, build 1.60.1.71542): the item's use is Spell 1318944, "Marks your
/// target, increasing your Critical Strike chance against them by $s1% for $d. This effect is
/// doubled against Orcs and Ogres." with the aura description "Chance to be critically struck by
/// the caster increased by $w1%.". Its one effect, SpellEffect 1352648, is aura 306 (crit chance
/// for the caster) of 5 on the target (implicit target 6), and the row lasts 20000 ms. The live
/// item row gives the use a 300000 ms cooldown and 20000 ms on category 1141, the reference's
/// trinket category. No row carries the doubling: it is the description's literal, as Second
/// Wind's is ([`FOREVER_AREA_BONUSES`]), so the mark is 10% when every target is an Orc or an
/// Ogre (`creatureFamilies`).
///
/// The mark raises the wearer's own crit chance against the marked target, so under Forever's
/// rules the use activates an aura of a crit bonus on each of the wearer's spells that hits an
/// enemy: melee and ranged attacks, spells and the item procs they cast. Heals are left out (they
/// land on friends), and so are pets and guardians, which are not the caster. The fight's crit
/// chance does not tell its targets apart, so with several targets the bonus reaches each of them,
/// not only the one the mark is on.
pub(crate) const BLACKHANDS_BREADTH: i32 = 13965;

/// The use spell of Blackhand's Breadth, whose name the aura carries.
pub(crate) const BLACKHANDS_BREADTH_MARK: i32 = 1318944;

/// The label of the mark's aura on the wearer.
pub(crate) const BLACKHANDS_BREADTH_AURA: &str = "Blackhand's Breadth";

/// The families the mark is doubled against, and the multiplier ([`BLACKHANDS_BREADTH`]).
pub(crate) const BLACKHANDS_BREADTH_VERSUS: (&[&str], f64) =
    (&["CreatureFamilyOrc", "CreatureFamilyOgre"], 2.0);

/// The crit chance in percent the mark adds to the wearer's hits against the encounter's
/// targets: the row's 5, doubled when every target is an Orc or an Ogre.
pub(crate) fn blackhands_breadth_crit_percent(env: &Environment) -> f64 {
    let base = must_find(BLACKHANDS_BREADTH_MARK).effect_n(1).base_points;
    let (kinds, multiplier) = BLACKHANDS_BREADTH_VERSUS;
    if every_target_is(env, kinds) {
        base * multiplier
    } else {
        base
    }
}

/// Area bonuses of spells whose pinned rows carry no `AreaBonusGroups`, under Forever's rules: the
/// spell, the area groups (`spelldata::area`) and the multiplier of its amount there. Each client
/// description says the effect "is doubled" in those areas (Spell, client 1.60.1.71427), and no row
/// carries the doubling itself, as with Golden Banana's (`tests/forever_area_type_request_20261207.rs`):
///
/// - Second Wind (11819, use spell 15604): "Restores $s1 Mana every $t1 sec for $d. This effect is
///   doubled in Mountainous areas." (group 9165).
/// - Sanctified Orb (20512, use spell 24865): "Restores $s1 Mana. This effect is doubled in
///   Wasteland and Haunted areas." (groups 9163 and 9202).
/// - Mark of Tyranny (13966, use spell 1287842, Bastion of Tyranny): "Increases maximum health by
///   $s1 for $d. This effect is doubled in Strongholds and Cities." (group 9326).
pub(crate) const FOREVER_AREA_BONUSES: [(i32, &[i32], f64); 3] = [
    (15604, &[9165], 2.0),
    (24865, &[9163, 9202], 2.0),
    (1287842, &[9326], 2.0),
];

/// The multiplier of a spell's amount in the encounter's areas from [`FOREVER_AREA_BONUSES`] under
/// Forever's rules; 1 elsewhere, for any other spell and under the reference's rules.
pub(crate) fn forever_area_amount(env: &Environment, spell_id: i32) -> f64 {
    if env.sim.rules != super::sim::Rules::Forever {
        return 1.0;
    }
    FOREVER_AREA_BONUSES
        .iter()
        .find(|(id, groups, _)| {
            *id == spell_id
                && groups.iter().any(|&group| {
                    super::shared_auras::in_area(
                        env,
                        super::spelldata::area::area_type_of_group(group),
                    )
                })
        })
        .map_or(1.0, |(_, _, multiplier)| *multiplier)
}

/// Items whose only effect acts on a kind of creature no request can name, so under Forever's
/// rules they register nothing. Swine Fists (10760): "Equip: Spells and attacks against Swine deal
/// 2 Nature damage." (Wowhead's Forever tooltip, 29 November 2026). The reference registers its
/// proc (1293783, triggering 1293782) on every hit, as the client rows carry no target
/// restriction the export reads; the client has no Swine creature type, so no fight holds a
/// target it would hit. Before this a player wearing them gained the damage against every boss
/// (#feedback, 29 November 2026: Swine Fists ranked over gloves with more of both stats).
pub(crate) const UNREACHABLE_CREATURE_ITEMS: [i32; 1] = [10760];

/// Whether this item's effect only acts on a creature no request can name
/// ([`UNREACHABLE_CREATURE_ITEMS`]).
pub(crate) fn unreachable_creature_item(item: i32) -> bool {
    UNREACHABLE_CREATURE_ITEMS.contains(&item)
}

/// Off hands whose on-use is a drink the player must sit for, so under Forever's rules it is never
/// drunk in a fight: the item keeps its stats and registers no on-use. Each live Forever tooltip
/// (Wowhead, 30 November 2026) says "Must remain seated while drinking.":
///
/// - Skum's Bucket (273137): "Use: Restores 835 mana over 24 sec." (10 Min Cooldown)
/// - Bael'dun Tankard (286541): "Use: Restores 1345 mana over 27 sec." (10 Min Cooldown)
/// - Lapidis Tankard of Tidesippe (4696): "Use: Restores 1915 mana over 30 sec." (10 Min Cooldown)
///
/// The reference registers each as `NewSimpleStatActive` (`forever_items_generated::ITEMS`), a
/// mana regeneration buff used on cooldown in combat, so a caster holding one gained free mana
/// every ten minutes (#bugs, 30 November 2026). Sitting down ends on any action, and the drink
/// with it, so in a fight it restores nothing.
pub(crate) const SEATED_DRINK_ITEMS: [i32; 3] = [273137, 286541, 4696];

/// Whether this item's on-use is a drink only a seated player can take ([`SEATED_DRINK_ITEMS`]).
pub(crate) fn seated_drink_item(item: i32) -> bool {
    SEATED_DRINK_ITEMS.contains(&item)
}

/// After a chance on hit item or proc registered its spell: a hit that deals more to some creature
/// types or families takes its multiplier as the spell's damage multiplier when every target is of
/// one, as a fight's targets are of one type (Serpentbane Crown's use reads its Beasts the same
/// way).
pub(crate) fn apply_creature_type_damage(env: &mut Environment, item: i32) {
    let Some(versus) = CREATURE_TYPE_DAMAGE_ITEMS
        .iter()
        .find(|versus| versus.item_id == item)
    else {
        return;
    };
    if !every_target_is(env, versus.creature_types) {
        return;
    }
    let unit = env.player;
    let spell = env
        .sim
        .get_spell(unit, &ActionId::spell(versus.spell_id))
        .expect("the chance on hit registered its spell");
    env.sim.spell_mut(spell).damage_multiplier *= versus.multiplier;
}

/// The items whose equip effect raises the Feral Combat skill, by item and amount.
///
/// Spiderchitin Wrap (280016): "Equip: Increases Feral Combat +1." (Wowhead's Forever tooltip, 13
/// November 2026). ItemEffect 238248 is an equip (trigger type 1) of Increased Feral Combat
/// (1320726), whose SpellEffect 1355535 is a skill aura (30) of 1 on skill line 3014. SkillLine
/// 3014 is "Feral Combat", in the Weapon Skills category (6) beside Swords and Defense, and
/// SkillRaceClassInfo 2554 gives it to Druids alone (ClassMask 1024), through the Feral Combat
/// spell 1306742, a weapon proficiency (effect 25). It is read as the weapon skill a Druid's forms
/// attack with (`Sim::update_weapon_skills`); anyone else has no such line and gains nothing.
///
/// Matriarch's Prowlers (286616), leather feet, carry the same line and the same equip spell
/// (ItemEffect 238174, client 1.60.1.70938, 14 November 2026).
/// Grovekeeper Armor (280988) and Sorlandris (278477) also grant +1 in their December 10 tooltips.
pub(crate) const FERAL_COMBAT_SKILL_ITEMS: [(i32, f64); 4] =
    [(278477, 1.0), (280016, 1.0), (280988, 1.0), (286616, 1.0)];

/// The Feral Combat skill the item raises, if it is one of these.
pub(crate) fn feral_combat_skill(item: i32) -> Option<f64> {
    FERAL_COMBAT_SKILL_ITEMS
        .iter()
        .find(|(id, _)| *id == item)
        .map(|(_, amount)| *amount)
}

/// Equip lines that raise the off hand's chance to hit, in percent. Vaelorian's Clutches (278264):
/// "Improves your chance to hit with Off Hand attacks by 2.0%." is its equip spell Increased Off
/// Hand Hit 02 (1306681), a hit chance aura (54) of 2 on the wearer (SpellEffect 1334173, client
/// 1.60.1.71346). It is a hit bonus on the off hand's attacks, white and special, as Dual Wield
/// Specialization's and Furious Precision's are, held by the item's permanent aura.
pub(crate) const OFF_HAND_HIT_ITEMS: [(i32, &str, f64); 1] =
    [(278264, "Vaelorian's Clutches", 2.0)];

/// The item's name and its off hand hit percent, if it is one of these.
pub(crate) fn off_hand_hit(item: i32) -> Option<(&'static str, f64)> {
    OFF_HAND_HIT_ITEMS
        .iter()
        .find(|(id, _, _)| *id == item)
        .map(|(_, name, percent)| (*name, *percent))
}

/// The live client items whose equip line takes a share off what spells cost: the item, its name and
/// the percent. "Reduces the Mana cost of spells by 1%." is Efficiency - Mana 01 (1306650), a power
/// cost aura (72) of -1 on mana over school mask 126, every school but Physical (SpellEffect
/// 1334130, client 1.60.1.71427), held by the item's permanent aura.
pub(crate) const SPELL_COST_ITEMS: [(i32, &str, f64); 1] = [(278238, "Thornrot Treads", -1.0)];

/// The item's name and the percent it adds to spells' mana costs, if it is one of these.
pub(crate) fn spell_cost(item: i32) -> Option<(&'static str, f64)> {
    SPELL_COST_ITEMS
        .iter()
        .find(|(id, _, _)| *id == item)
        .map(|(_, name, percent)| (*name, *percent))
}

/// The equip damage procs, as `forever_items_generated::ITEMS` lists the reference's (Fiery Plate
/// Gauntlets, Coldflame Saber): the equip aura's row is the trigger and the row it casts the
/// damage.
pub(crate) const EQUIP_DAMAGE_PROC_ITEMS: &[Registration] = &[
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            trigger_spell_id: 1293980,
            buff_spell_id: 18083,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 9419,
            item_name: "Galgann's Firehammer",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            trigger_spell_id: 1294939,
            buff_spell_id: 1294940,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 274603,
            item_name: "Dreadfrost Saber",
        }],
    ),
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            trigger_spell_id: 1295064,
            buff_spell_id: 1295065,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 274608,
            item_name: "Maw of Min'loth",
        }],
    ),
    // Skullflame Shield has two independent listeners with the same incoming melee mask.
    // The generated registration supplies Drain Life. The other equip row casts Flamestrike
    // on the enemies around the wearer (data/items.jsonl and data/spells.jsonl).
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            trigger_spell_id: 18816,
            buff_spell_id: 18818,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 1168,
            item_name: "Skullflame Shield - Flamestrike",
        }],
    ),
    // Bolt's Charged Eyeball's equip aura hears the damage the wearer deals, ticks included, and
    // casts a Nature hit on the unit it landed on (docs/mechanics.md).
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            trigger_spell_id: 1311505,
            buff_spell_id: 1315996,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 280032,
            item_name: "Bolt's Charged Eyeball",
        }],
    ),
    // Farraki Kris's equip aura hears the wearer's harmful spells and casts a Periodic Leech on
    // the target (docs/mechanics.md).
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            trigger_spell_id: 1294644,
            buff_spell_id: 1294645,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 274647,
            item_name: "Farraki Kris",
        }],
    ),
    // Soulrip Staff's equip aura hears the wearer's harmful spells, as Farraki Kris's does, and
    // casts a Shadow hit on the target, at most once a second (docs/mechanics.md).
    Registration::Proc(
        ProcKind::Damage,
        SpellDataProc {
            trigger_spell_id: 1307315,
            buff_spell_id: 1307288,
            ..SpellDataProc::EMPTY
        },
        &[ItemVariant {
            item_id: 278229,
            item_name: "Soulrip Staff",
        }],
    ),
];

/// The item's equip damage proc, expanded to its variant, if it is one of these.
pub(crate) fn equip_damage_proc(item: i32) -> Option<SpellDataProc> {
    equip_damage_procs().find(|cfg| cfg.item_id == item)
}

/// Every equip damage proc, expanded to its variants.
pub(crate) fn equip_damage_procs() -> impl Iterator<Item = SpellDataProc> {
    EQUIP_DAMAGE_PROC_ITEMS
        .iter()
        .flat_map(|registration| match registration {
            Registration::Proc(_, cfg, variants) => expand_variants(*cfg, variants),
            _ => Vec::new(),
        })
}

/// The item's damage on-use, if it is one of these.
pub(crate) fn on_use_damage_item(item: i32) -> Option<&'static OnUseDamageItem> {
    ON_USE_DAMAGE_ITEMS.iter().find(|use_| use_.item_id == item)
}

/// The spell row an on-use item's use casts.
pub(crate) fn on_use_damage_row(item: i32) -> Option<&'static Spell> {
    on_use_damage_item(item).map(|use_| must_find(use_.spell_id))
}

/// Go `registerSpellDataOnUseCooldown` over `spellDataProcDamageSpell`, with the item effect's
/// cooldowns: the use is the item's action and a DPS cooldown.
pub(crate) fn apply_on_use_damage(env: &mut Environment, use_: &OnUseDamageItem) {
    let unit = env.player;
    let row = must_find(use_.spell_id);
    let mut config = spell_data_proc_damage_spell(env, row, false);
    config.action_id = ActionId::item(use_.item_id);
    config.cast = resolve_spell::cast(row);
    config.cast.cd = Cooldown {
        timer: Some(env.sim.new_timer(unit)),
        duration: use_.cooldown_ms * MILLISECOND,
    };
    config.cast.shared_cd = Cooldown {
        timer: Some(env.sim.category_timer(unit, use_.category)),
        duration: use_.category_cooldown_ms * MILLISECOND,
    };
    let spell = env.sim.register_spell(unit, config);
    env.sim.add_major_cooldown(
        unit,
        MajorCooldown {
            spell,
            priority: 0,
            cooldown_type: cooldown_type::DPS,
            allow_spell_queueing: false,
            timings: Vec::new(),
        },
    );
}

/// The stat on-use items: the client row's item effect holds the use (its buff, stats, duration
/// and cooldowns), and `shared_on_use`'s `SimpleStatActive` registers it as it does a reference
/// trinket's.
///
/// Heart of the Primeval (274615): "Use: Increases damage and healing done by magical spells and
/// effects by up to 19 for 30 sec. (6 Min Cooldown)" (Wowhead's Forever tooltip, 12 November
/// 2026). The client's rows (wago.tools `product=wowf`, 12 November 2026): ItemEffect 234049 is a
/// use (trigger type 0) of Heart of the Primeval (1295233) with no cooldowns of its own (-1), so
/// the spell's stand: SpellCooldowns 99612 has a recovery of 360000 ms and a category recovery of
/// 30000 ms on SpellCategories 184157's category 1141, the one the reference's stat trinkets
/// share. SpellEffect 1317148 is a damage done aura (13) of 19 on every magic school (mask 126)
/// and 1348726 a healing done aura (135) of 19; SpellMisc 842632 has DurationIndex 9, 30 sec.
///
/// Lucky Shovelnose Tuft (280060): "Use: Increases your chance to Dodge by 5% for 15 sec. (5 Min
/// Cooldown)" (Wowhead's Forever tooltip, 14 November 2026). The client's rows (wago.tools
/// `product=wowf`, build 1.60.1.70938, 14 November 2026): ItemEffect 237439 is a use (trigger
/// type 0) of Lucky Shovelnose Snout (1315844) on the item's own cooldowns, 300000 ms and 15000 ms
/// on category 2554. SpellEffect 1348362 is a dodge percent aura (49) of 5 on the wearer;
/// SpellMisc 862027 has DurationIndex 8, 15 sec. The row holds the 5% as 60 Dodge rating, 12 a
/// percent, as the reference rows hold dodge. The buff is a survival cooldown
/// (`StatBuffAura::infer_cd_type`), as a reference dodge trinket's would be.
///
/// Flamebreak Talisman (280071): "Use: Increase your agility by 33 for 30 sec. If there is an
/// elemental nearby, gain an additional 33. (5 Min Cooldown)" (the same sources). ItemEffect
/// 236650 is a use of Flamebreak Talisman (1315878) on 300000 ms and 30000 ms of category 1141
/// (SpellCooldowns 101402 and SpellCategories 188378 state the same). SpellEffect 1348442 is an
/// Agility aura (29, stat 1) of 33 on the wearer and SpellMisc 862061 has DurationIndex 9, 30
/// sec. SpellEffect 1348471 is the same aura of 33 a second time, with the same target and no
/// condition in any row (no SpellAuraRestrictions or SpellTargetRestrictions row; the aura's
/// description adds the two, `$w1+$w2`): the server decides when "an elemental nearby" holds, and
/// nothing says whether that is the target, any enemy or a friendly elemental, or how near. A
/// fight here holds no enemy but its targets, so the second 33 is granted when every target is an
/// Elemental (`ON_USE_STAT_VERSUS_ITEMS`) and the use is the first 33 alone against any other.
pub(crate) const ON_USE_STAT_ITEMS: &[i32] = &[274615, 280060, 280071];

/// Whether the item is one of the stat on-use items.
pub(crate) fn on_use_stat_item(item: i32) -> bool {
    ON_USE_STAT_ITEMS.contains(&item)
}

/// Stat procs whose chance the live game states, or its logs measure, and the pinned client's
/// row does not, by item.
///
/// Darkmoon Card: Blue Dragon (19288): "Equip: 3% chance on successful spellcast to increase your
/// Spirit by 150 for 15 sec. (Proc chance: 3%)" (Wowhead's Forever tooltip of the item and of its
/// equip spell, Aura of the Blue Dragon 23688, 27 November 2026). The pinned client's row of 23688
/// rolls 2%, and so does the row wago.tools serves for `product=wowf` that day (SpellAuraOptions
/// 132982): the 3% is a hotfix the build's own table does not carry. The buff, Aura of the Blue
/// Dragon (23684), is the reference's: 150 Spirit for 15 sec.
///
/// Draconic Infused Emblem (22268): "Equip: Chance on harmful spellcast to increase your spell
/// damage and healing by up to 35 for 10 sec" (the in-game tooltip; a MythicSim Discord report of
/// 7 December 2026 that the buff read as up all fight). No source states the chance: the client's
/// row of the trigger (1318931) holds `ProcChance` 100 with the "always" source, which the
/// reference rolls on every harmful cast, so the 10 sec buff (1318930) never dropped. Public
/// Forever logs measure it (forever.warcraftlogs.com, the 198 newest dungeon reports listed on
/// 7 December 2026, client 1.60.1.71309; 80 carry the buff, on 108 wearers):
///
/// - 3,304 of the 3,336 times the buff left a wearer were 10 sec after its last proc, and 3,386 of
///   6,127 procs landed with the buff down: it runs out all the time.
/// - Of 4,775 gaps between two procs inside one fight the median is 6.3 sec, 37% are over 13 sec
///   and 792 are under 1 sec (an area spell rolls for each target it hits), so there is no
///   internal cooldown.
/// - Procs a harmful cast, wand shots left out, on the 24 casters with the most procs (22 mages,
///   a druid and a warlock): 2,982 in 24,958, 0.119; each wearer 0.066 to 0.230, median 0.133.
///   The two who cast under 8% area spells (FyBKdgW2Z8Vqhz6N and TKajQ9cgRNPk1DBZ): 239 in 2,272,
///   0.105. Rounded to the nearest 0.05, 10% a cast.
const LIVE_STAT_PROC_CHANCES: &[(i32, f64)] = &[(19288, 0.03), (22268, 0.10)];

/// The chance the live game states for the item's stat proc, or that its logs measure where
/// nothing states one, where it is not the pinned row's.
pub(crate) fn live_stat_proc_chance(item: i32) -> Option<f64> {
    LIVE_STAT_PROC_CHANCES
        .iter()
        .find(|(id, _)| *id == item)
        .map(|(_, chance)| *chance)
}
