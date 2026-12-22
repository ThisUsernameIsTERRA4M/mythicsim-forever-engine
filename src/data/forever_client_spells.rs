//! Spell rows of the live Forever client that the pinned store (`data/spells.jsonl`) lacks, for
//! the effect items `src/prepare/forever_effect_items.rs` models. Under Forever's rules only those
//! items name them; no reference row does.
//!
//! The client ships part of each row encrypted, so each field below says where it comes from:
//!
//! - wago.tools `product=wowf` (10 November 2026): SpellName, SpellEffect (Serpentbane's three
//!   readable effects), SpellCategories (defense type, mechanic) and ItemEffect (the item's
//!   trigger and cooldowns, in `forever_effect_items.rs`).
//! - The item's Wowhead Forever tooltip (10 November 2026), for what the encrypted rows hold:
//!   SpellMisc (school, duration, attributes) and the Rock on Stick weapons' SpellEffect rows,
//!   whose wago rows are unreadable (853501, 856584: a trigger spell of 8192 and a variance of 18).
//!
//! Dreadfrost Saber's two rows (1294939 and 1294940) are not encrypted: every field of theirs is
//! the client's, read from wago.tools `product=wowf` on 10 November 2026 (the tables of build
//! 1.60.1.70707, which it serves).
//!
//! Maw of Min'loth's two rows (1295064 and 1295065) are not encrypted either: every field of
//! theirs is the client's, read from wago.tools `product=wowf` on 11 November 2026.
//!
//! Nor is Toofbreaker's row (1320269): every field of it is the client's, read from wago.tools
//! `product=wowf` on 11 November 2026 (the tables of build 1.60.1.70888).
//!
//! Nor are Pyromancer's Baton's Ablaze (1320925) and Sword of Dismemberment's Dismember
//! (1324687): every field of theirs is the client's, read from wago.tools `product=wowf` on 13
//! November 2026 (the tables of build 1.60.1.70888).
//!
//! Nor is Lightcrest Hammer's Smite (1299631): every field of it is the client's, read from
//! wago.tools `product=wowf` on 13 November 2026 (the tables of build 1.60.1.70888).
//!
//! Nor are Farraki Kris's equip spell (1294644) and the Blood Sacrifice it casts (1294645): every
//! field of theirs is the client's, read from wago.tools `product=wowf` on 13 November 2026 (the
//! tables of build 1.60.1.70888).
//!
//! Nor are the rows of Zealot Plate's mana when struck and Girdle of Extracted Answers' damage on a
//! block (`src/prepare/forever_tank_procs.rs`): Proc Self Energize 88 (1294668), Zealotry
//! (1294666) and Shield Spike (1308777). Every field of theirs is the client's, read from
//! wago.tools `product=wowf` on 13 November 2026 (the tables of build 1.60.1.70888): SpellEffect,
//! SpellAuraOptions, SpellMisc, SpellCooldowns, SpellCategories and SpellLevels, beside Wowhead's
//! Forever tooltips of the same day. (Krol'dok Battlegear's four and five piece rows, 1324296 to
//! 1324309, are in the pinned store.)
//!
//! Nor are Jom-jom's Gabbar's Bolder'ok Boulder (1295736) and Deadhead Blade's Grass Killer
//! (1293518): every field of theirs is the client's, read from wago.tools `product=wowf` with
//! `build=1.60.1.70938` on 15 November 2026. Weed Whacker's larger Grass Killer (1293568) is the
//! same row with twice the damage, read from `build=1.60.1.70959` on 18 November 2026.
//!
//! Nor are Bolt's Charged Eyeball's Grounded Electroshocks (1311505) and the Grounded
//! Electroshock it casts (1315996): every field of theirs is the client's, read from wago.tools
//! `product=wowf` with `build=1.60.1.70938` on 16 November 2026.
//!
//! Nor are Soulrip Staff's equip spell (1307315) and the Soulrip it casts (1307288): every field
//! of theirs is the client's, read from wago.tools `product=wowf` with `build=1.60.1.71346` on 12
//! December 2026.
//!
//! Nor are Yjn'raathma, Sword of the Still Wind's chance on hit (1306933) and Secare'alas, Edge of
//! Shattering Skies' Skyshatter (1307696): every field of theirs is the client's, read from
//! wago.tools `product=wowf` on 13 December 2026 (SpellEffect and SpellMisc of build
//! 1.60.1.71309, the rest of 1.60.1.71346).
//!
//! Nor is Wyr'raendor, the Rotcleaver's Rotcleaver (1306622): every field of it is the client's,
//! read from wago.tools `product=wowf` on 13 December 2026 (SpellMisc 853311, SpellEffect 1334089
//! to 1334091, SpellLevels 152978 and SpellCategories 186690; it has no SpellAuraOptions or
//! SpellCooldowns row).
//!
//! Nor is Hexcalibur's chance on hit (1308843): every field of it is the client's, read from
//! wago.tools `product=wowf` on 21 December 2026 (build 1.60.1.71542: SpellMisc 855558,
//! SpellEffect 1337606 and 1337607, SpellLevels 153149 and SpellCategories 187129; it has no
//! SpellAuraOptions or SpellCooldowns row).
//!
//! Nor is Featherstorm Longbow's Storm Shot (1306765): every field of it is the client's, read
//! from wago.tools `product=wowf` on 22 December 2026 (build 1.60.1.71542: SpellMisc 853453,
//! SpellEffect 1334310 and SpellLevels 153003; it has no SpellCategories, SpellAuraOptions or
//! SpellCooldowns row).
//!
//! A field the client hides and no tooltip states is left at zero: no range check, no missile
//! travel, no spell power or attack power share. The one exception is `PERIODIC_CAN_CRIT`, which
//! every Forever-added physical and Fire periodic damage row in the pinned store carries (19 of
//! the 20 at ids from 1280000; Burning Shell is the one without).

use super::spells::{Effect, Spell};

/// `ATTR_EX_8_PERIODIC_CAN_CRIT`, in the ninth attribute word.
const PERIODIC_CAN_CRIT: u32 = 0x200;

/// The rows, by id.
pub(crate) fn rows() -> Vec<Spell> {
    let mut attr = [0; 17];
    attr[8] = PERIODIC_CAN_CRIT;
    vec![
        // Serpentbane Crown's use (ItemEffect 234016): "Inflict 89 to 112 Fire damage to your
        // current target and an additional 225 damage over 10 sec. Inflicts 2 times as much
        // damage to Beast and Serpentine targets."
        Spell {
            id: 1295039,
            name: "Serpentbane".to_string(),
            // Tooltip: Fire damage.
            school: 4,
            attr,
            // Tooltip: over 10 sec, five ticks of the effect's 2 sec period.
            duration_ms: 10_000,
            // SpellCategories 184090: magic.
            defense_type: 1,
            effects: vec![
                // SpellEffect 1316823: School Damage of 100, variance 0.23 (88.5 to 111.5, the
                // tooltip's 89 to 112), no coefficient.
                Effect {
                    id: 1_316_823,
                    spell_id: 1_295_039,
                    index: 0,
                    effect_type: 2,
                    base_points: 100.0,
                    variance: f64::from(0.23_f32),
                    pvp_mult: 1.0,
                    chain_amp: 1.0,
                    target: [6, 0],
                    ..Effect::default()
                },
                // SpellEffect 1353171: Periodic Damage of 45 every 2 sec (225 over 10 sec), no
                // coefficient.
                Effect {
                    id: 1_353_171,
                    spell_id: 1_295_039,
                    index: 1,
                    effect_type: 6,
                    aura: 3,
                    base_points: 45.0,
                    period_ms: 2000,
                    pvp_mult: 1.0,
                    chain_amp: 1.0,
                    target: [6, 0],
                    ..Effect::default()
                },
                // SpellEffect 1353172: no effect type, base points 2: the "2 times as much
                // damage" against Beasts, which the server applies and the export restates
                // (`forever_effect_items::CREATURE_TYPE_MULTIPLIER`).
                Effect {
                    id: 1_353_172,
                    spell_id: 1_295_039,
                    index: 2,
                    base_points: 2.0,
                    pvp_mult: 1.0,
                    chain_amp: 1.0,
                    ..Effect::default()
                },
            ],
            ..Spell::default()
        },
        rock_to_the_face(1_306_816, "Bigger Rock to the Face", 853_501, 14.0),
        rock_to_the_face(1_309_967, "Rock to the Face", 856_584, 7.0),
        dreadfrost_saber_trigger(),
        dreadfrost_saber_damage(),
        maw_of_minloth_trigger(),
        maw_of_minloth_leech(),
        toofbreak(),
        split(),
        ablaze(),
        dismember(),
        blood_sacrifice_trigger(),
        blood_sacrifice(),
        smite(),
        rotcleaver(),
        bolderok_boulder(),
        grass_killer(),
        weed_whacker_grass_killer(),
        grounded_electroshocks(),
        grounded_electroshock(),
        zealot_plate_trigger(),
        zealot_plate_energize(),
        shield_spike(),
        soulrip_trigger(),
        soulrip(),
        yjnraathma(),
        skyshatter(),
        hexcalibur(),
        storm_shot(),
    ]
}

/// Featherstorm Longbow's chance on hit (trigger type 2, no rate and no cooldown stated): "Strike
/// your ranged target with a Storm Shot for 90 to 134 Nature damage." The row is its own trigger.
/// It has no SpellCategories row, so no defense type: the hit goes on the magic table, as a
/// Nature proc row's does.
fn storm_shot() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 853453: Attributes_0 262144, Attributes_3 65536, Attributes_4 8388608 and
    // Attributes_15 8192.
    attr[0] = 262_144;
    attr[3] = 65_536;
    attr[4] = 8_388_608;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_306_765,
        name: "Storm Shot".to_string(),
        // SpellMisc 853453: SchoolMask 8, Nature.
        school: 8,
        attr,
        // SpellLevels 153003: SpellLevel 1.
        spell_level: 1,
        // SpellMisc 853453: RangeIndex 13, SpellRange's 50000 yards ("Anywhere").
        max_range: 50_000.0,
        // SpellMisc 853453: Speed 35, a missile.
        speed: 35.0,
        // SpellEffect 1334310: School Damage (2) of 112 to the target (6), variance 0.39 (90.1
        // to 133.9, the tooltip's 90 to 134), with no spell power or attack power coefficient.
        // The row held 105 (85 to 125) up to client 1.60.1.71427.
        effects: vec![Effect {
            id: 1_334_310,
            spell_id: 1_306_765,
            index: 0,
            effect_type: 2,
            base_points: 112.0,
            spell_level: 1,
            variance: 0.390_243_887_9,
            pvp_mult: 1.0,
            chain_amp: 1.0,
            target: [6, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// Jom-jom's Gabbar's chance on hit (ItemEffect 234122, trigger type 2, no rate and no cooldown
/// stated): "Launch a boulder, dealing 98 Physical damage." The row is its own trigger, as a
/// reference chance on hit weapon's is.
fn bolderok_boulder() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 843131: Attributes_0 262144 and Attributes_15 8192.
    attr[0] = 262_144;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_295_736,
        name: "Bolder'ok Boulder".to_string(),
        // SpellMisc 843131: SchoolMask 1, Physical.
        school: 1,
        attr,
        // SpellLevels 152280: SpellLevel 43.
        spell_level: 43,
        // SpellMisc 843131: RangeIndex 6, SpellRange's 100 yards.
        max_range: 100.0,
        // SpellCategories 184301: ranged.
        defense_type: 3,
        // SpellEffect 1317973: School Damage (2) of 98 to the target (6), with no variance and no
        // spell power or attack power coefficient.
        effects: vec![Effect {
            id: 1_317_973,
            spell_id: 1_295_736,
            index: 0,
            effect_type: 2,
            base_points: 98.0,
            spell_level: 43,
            pvp_mult: 1.0,
            chain_amp: 1.0,
            target: [6, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// Deadhead Blade's chance on hit (ItemEffect 233730, trigger type 2, no rate and no cooldown
/// stated): "Assault the target with a dangerous toxin, dealing 50 to 76 Nature damage. Deals 3
/// times as much damage to Plants." The row is its own trigger, a Nature hit on the magic table.
/// SpellMisc 840948, SpellLevels 152075, SpellCategories 183662; SpellEffect 1314222 is the
/// School Damage of 63 (49.77 to 76.23, the tooltip's 50 to 76) and 1314223 the Dummy.
fn grass_killer() -> Spell {
    grass_killer_row(1_293_518, [1_314_222, 1_314_223], 63.0)
}

/// Weed Whacker's chance on hit (ItemEffect 233728, trigger type 2, no rate and no cooldown
/// stated): "Assault the target with a dangerous toxin, dealing 100 to 152 Nature damage. Deals 3
/// times as much damage to Plants." Its own Grass Killer row, the blade's in every field but the
/// damage. SpellMisc 840998, SpellLevels 152082, SpellCategories 183682; SpellEffect 1314320 is
/// the School Damage of 126 (99.54 to 152.46, the tooltip's 100 to 152) and 1314321 the Dummy.
fn weed_whacker_grass_killer() -> Spell {
    grass_killer_row(1_293_568, [1_314_320, 1_314_321], 126.0)
}

/// A Grass Killer row: the spell, its two SpellEffect ids and the base points of its damage.
fn grass_killer_row(id: i32, effect_ids: [i32; 2], damage: f64) -> Spell {
    let mut attr = [0; 17];
    // SpellMisc: Attributes_15 8192 and nothing else.
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id,
        name: "Grass Killer".to_string(),
        // SpellMisc: SchoolMask 8, Nature.
        school: 8,
        attr,
        // SpellLevels: SpellLevel 58.
        spell_level: 58,
        // SpellMisc: RangeIndex 4, SpellRange's 30 yards.
        max_range: 30.0,
        // SpellCategories: magic. Its dispel type, poison (4), is not a field of the row.
        defense_type: 1,
        effects: vec![
            // School Damage (2) to the target (6), variance 0.42, with no spell power or attack
            // power coefficient.
            Effect {
                id: effect_ids[0],
                spell_id: id,
                index: 0,
                effect_type: 2,
                base_points: damage,
                spell_level: 58,
                variance: 0.42,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                target: [6, 0],
                ..Effect::default()
            },
            // A Dummy (3) with base points 3 on the target (6): the "3 times as much damage" to
            // Plants, which the server applies and preparation restates against a target of the
            // Plant creature family (`forever_effect_items::CREATURE_TYPE_DAMAGE_ITEMS`): the
            // client's creature types (CreatureType) have no Plant.
            Effect {
                id: effect_ids[1],
                spell_id: id,
                index: 1,
                effect_type: 3,
                base_points: 3.0,
                spell_level: 58,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                target: [6, 0],
                ..Effect::default()
            },
        ],
        ..Spell::default()
    }
}

/// Bolt's Charged Eyeball's equip spell (ItemEffect 236825, trigger type 1, on equip): "Dealing
/// damage has a chance to deal 60 Nature damage to you or your current target. Deals 3 times as
/// much damage to Dinosaurs. (Proc chance: 15%, 3s cooldown)". An aura on the wearer that casts
/// another spell on a hit, as Dreadfrost Saber's does.
fn grounded_electroshocks() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 862178: Attributes_0 64 (a passive) and nothing else.
    attr[0] = 64;
    Spell {
        id: 1_311_505,
        name: "Grounded Electroshocks".to_string(),
        // SpellMisc 862178: SchoolMask 1, the aura's own. The damage is the other row's.
        school: 1,
        attr,
        // SpellAuraOptions 248082: ProcChance 15 (the tooltip's 15%), ProcCategoryRecovery 3000
        // (the tooltip's 3s cooldown) and ProcTypeMask 332116: melee swings, melee abilities,
        // ranged attacks, ranged abilities, harmful abilities, harmful spells and harmful
        // periodic damage dealt, the tooltip's "Dealing damage".
        proc_chance: 15,
        proc_flags: [332_116, 0],
        icd_ms: 3000,
        // The chance column is the roll (`proc_chance_source::COLUMN`, the default).
        ref_ids: vec![1_315_996],
        effects: vec![
            // SpellEffect 1341855: Apply Aura (6) of Dummy (4) on the caster, triggering 1315996.
            Effect {
                id: 1_341_855,
                spell_id: 1_311_505,
                index: 0,
                effect_type: 6,
                aura: 4,
                pvp_mult: 1.0,
                trigger_id: 1_315_996,
                chain_amp: 1.0,
                target: [1, 0],
                ..Effect::default()
            },
            // SpellEffect 1351835: Apply Aura (6) of Dummy (4) on the caster, base points 3: the
            // "3 times as much damage" to Dinosaurs, which the server applies and preparation
            // restates against a target of the Dinosaur creature family
            // (`forever_effect_items::CREATURE_TYPE_DAMAGE_ITEMS`): the client's creature types
            // (CreatureType) have no Dinosaur.
            Effect {
                id: 1_351_835,
                spell_id: 1_311_505,
                index: 1,
                effect_type: 6,
                aura: 4,
                base_points: 3.0,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                target: [1, 0],
                ..Effect::default()
            },
        ],
        ..Spell::default()
    }
}

/// The spell Bolt's Charged Eyeball's aura casts: a Nature hit of 60. Its one effect aims at the
/// unit the proc names (implicit target 25, any unit): the unit the wearer's damage landed on.
/// No row holds a hit on the wearer, or a chance of one, beside it, so "to you or your current
/// target" is read as the row states it, a hit on the target.
fn grounded_electroshock() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 862172: Attributes_15 8192 and nothing else.
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_315_996,
        name: "Grounded Electroshock".to_string(),
        // SpellMisc 862172: SchoolMask 8, Nature.
        school: 8,
        attr,
        // SpellMisc 862172: RangeIndex 6, SpellRange's 100 yards.
        max_range: 100.0,
        // SpellCategories 188422: magic.
        defense_type: 1,
        // SpellEffect 1348627: School Damage (2) of 60 to the target (25), with no variance and
        // no spell power or attack power coefficient.
        effects: vec![Effect {
            id: 1_348_627,
            spell_id: 1_315_996,
            index: 0,
            effect_type: 2,
            base_points: 60.0,
            pvp_mult: 1.0,
            chain_amp: 1.0,
            target: [25, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// Wyr'raendor, the Rotcleaver's chance on hit (trigger type 2, no rate and no cooldown stated):
/// "Deal 105 to 147 Nature damage to the target and their nearest ally. Deals 3 times as much
/// damage to Plants and Undead." The row is its own trigger, a Nature hit on the magic table that
/// chains to a second target.
fn rotcleaver() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 853311: Attributes_0 262144, Attributes_2 4096 and Attributes_15 8192.
    attr[0] = 262_144;
    attr[2] = 4_096;
    attr[15] = ATTR_15_BIT_13;
    let dummy = |id: i32, index: u8, base_points: f64| Effect {
        id,
        spell_id: 1_306_622,
        index,
        effect_type: 3,
        base_points,
        spell_level: 60,
        pvp_mult: 1.0,
        chain_amp: 1.0,
        target: [6, 0],
        ..Effect::default()
    };
    Spell {
        id: 1_306_622,
        name: "Rotcleaver".to_string(),
        // SpellMisc 853311: SchoolMask 8, Nature.
        school: 8,
        attr,
        // SpellLevels 152978: SpellLevel 60.
        spell_level: 60,
        // SpellMisc 853311: RangeIndex 6, SpellRange's 100 yards.
        max_range: 100.0,
        // SpellCategories 186690: magic.
        defense_type: 1,
        effects: vec![
            // SpellEffect 1334089: School Damage (2) of 126 to the target (6), variance 0.33
            // (105.2 to 146.8, the tooltip's 105 to 147), on 2 chain targets: the target and its
            // nearest ally. No spell power or attack power coefficient.
            Effect {
                id: 1_334_089,
                spell_id: 1_306_622,
                index: 0,
                effect_type: 2,
                base_points: 126.0,
                spell_level: 60,
                variance: 0.330_000_013_11,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                chain_targets: 2,
                target: [6, 0],
                ..Effect::default()
            },
            // SpellEffect 1334090: a Dummy (3) with base points 3, the "3 times as much damage"
            // to Plants and Undead, which the server applies and preparation restates
            // (`forever_effect_items::CREATURE_TYPE_DAMAGE_ITEMS`).
            dummy(1_334_090, 1, 3.0),
            // SpellEffect 1334091: a Dummy (3) with base points 1, which the tooltip does not
            // name.
            dummy(1_334_091, 2, 1.0),
        ],
        ..Spell::default()
    }
}

/// Hexcalibur's chance on hit (ItemEffect 236446, trigger type 2, no rate and no cooldown
/// stated): "Increases damage and healing done by magical spells and effects by up to 50 for 10
/// sec." The row is its own trigger and the buff it puts on the wearer. With no SpellAuraOptions
/// row it neither stacks nor holds charges, so a proc while it is up starts the 10 sec again.
fn hexcalibur() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 855558: Attributes_15 8192 and nothing else.
    attr[15] = ATTR_15_BIT_13;
    let aura = |id: i32, index: u8, aura: i32| Effect {
        id,
        spell_id: 1_308_843,
        index,
        // Apply Aura (6) on the caster (1), base points 50 of every magic school (misc 126),
        // bonus coefficient 1.
        effect_type: 6,
        aura,
        base_points: 50.0,
        spell_level: 60,
        sp_coef: 1.0,
        misc: 126,
        pvp_mult: 1.0,
        chain_amp: 1.0,
        target: [1, 0],
        ..Effect::default()
    };
    Spell {
        id: 1_308_843,
        name: "Hexcalibur".to_string(),
        // SpellMisc 855558: SchoolMask 32, Shadow.
        school: 32,
        attr,
        // SpellLevels 153149: SpellLevel 60.
        spell_level: 60,
        // SpellMisc 855558: DurationIndex 1, SpellDuration's 10 sec.
        duration_ms: 10_000,
        // SpellMisc 855558: RangeIndex 6, SpellRange's 100 yards.
        max_range: 100.0,
        // SpellCategories 187129: magic, dispelled as Magic.
        defense_type: 1,
        dispel_type: 1,
        effects: vec![
            // SpellEffect 1337606: Mod Damage Done (13), 50 to the magic schools.
            aura(1_337_606, 0, 13),
            // SpellEffect 1337607: Mod Healing Done (135), 50.
            aura(1_337_607, 1, 135),
        ],
        ..Spell::default()
    }
}

/// Lightcrest Hammer's chance on hit (ItemEffect 234878, trigger type 2, no rate and no cooldown
/// stated): "Smites a target for 105 Holy damage. Deals 2 times as much damage to Undead." The
/// row is its own trigger, a Holy hit on the magic table.
fn smite() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 846916: Attributes_15 8192 and nothing else.
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_299_631,
        name: "Smite".to_string(),
        // SpellMisc 846916: SchoolMask 2, Holy.
        school: 2,
        attr,
        // SpellLevels 152461: SpellLevel 30.
        spell_level: 30,
        // SpellMisc 846916: RangeIndex 6, SpellRange's 100 yards.
        max_range: 100.0,
        // SpellCategories 185137: magic.
        defense_type: 1,
        effects: vec![
            // SpellEffect 1323965: School Damage (2) of 105 to the target (6), with no variance
            // and no spell power or attack power coefficient.
            Effect {
                id: 1_323_965,
                spell_id: 1_299_631,
                index: 0,
                effect_type: 2,
                base_points: 105.0,
                spell_level: 30,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                target: [6, 0],
                ..Effect::default()
            },
            // SpellEffect 1323966: a Dummy (3) with base points 2 on the target (6): the "2 times
            // as much damage" to Undead, which the server applies and preparation restates
            // (`forever_effect_items::CREATURE_TYPE_DAMAGE_ITEMS`).
            Effect {
                id: 1_323_966,
                spell_id: 1_299_631,
                index: 1,
                effect_type: 3,
                base_points: 2.0,
                spell_level: 30,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                target: [6, 0],
                ..Effect::default()
            },
        ],
        ..Spell::default()
    }
}

/// Pyromancer's Baton's chance on hit (ItemEffect 238191, trigger type 2, no rate and no cooldown
/// stated): "Burns the target for 30 Fire damage every 3 sec for 9 sec." The row is its own
/// trigger, as a reference chance on hit weapon's is, and has the shape of Flaming Incinerator's
/// Incinerator (pinned row 1294537): a Fire damage over time alone, on the magic table.
fn ablaze() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 866630: Attributes_8 512 (`PERIODIC_CAN_CRIT`) and Attributes_15 8192, and
    // nothing else.
    attr[8] = PERIODIC_CAN_CRIT;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_320_925,
        name: "Ablaze".to_string(),
        // SpellMisc 866630: SchoolMask 4, Fire.
        school: 4,
        attr,
        // SpellMisc 866630: DurationIndex 105, SpellDuration's 9000 ms.
        duration_ms: 9000,
        // SpellMisc 866630: RangeIndex 577, SpellRange's 8 yards.
        max_range: 8.0,
        // SpellCategories 189172: magic defense, magic dispel.
        defense_type: 1,
        dispel_type: 1,
        // SpellAuraOptions 248366: ProcChance 101 and nothing else, as Incinerator's row. The
        // aura procs nothing; the importer writes a chance of 101 as `ALWAYS`.
        proc_chance: 101,
        proc_chance_source: 2,
        // SpellEffect 1355874: Apply Aura (6) of Periodic Damage (3) of 30 every 3000 ms on the
        // target (6), with no variance and no spell power or attack power coefficient.
        effects: vec![Effect {
            id: 1_355_874,
            spell_id: 1_320_925,
            index: 0,
            effect_type: 6,
            aura: 3,
            base_points: 30.0,
            period_ms: 3000,
            pvp_mult: 1.0,
            chain_amp: 1.0,
            target: [6, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// Sword of Dismemberment's chance on hit (ItemEffect 238815, trigger type 2, no rate and no
/// cooldown stated): "Dismember the target, inflicting 335 to 1005 Physical damage." The row is
/// its own trigger, as Toofbreak's is, a Physical hit on the melee table.
fn dismember() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 870298: Attributes_3 65536, Attributes_4 8388608 and Attributes_15 8192.
    attr[3] = 65_536;
    attr[4] = 8_388_608;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_324_687,
        name: "Dismember".to_string(),
        // SpellMisc 870298: SchoolMask 1, Physical.
        school: 1,
        attr,
        // SpellLevels 154036: SpellLevel 1.
        spell_level: 1,
        // SpellMisc 870298: RangeIndex 13, SpellRange's 50000 yards ("Anywhere").
        max_range: 50_000.0,
        // SpellCategories 189951: melee.
        defense_type: 2,
        // SpellEffect 1361623: School Damage (2) of 670 to the target (6), variance 1 (335 to
        // 1005, the tooltip's), with no spell power or attack power coefficient.
        effects: vec![Effect {
            id: 1_361_623,
            spell_id: 1_324_687,
            index: 0,
            effect_type: 2,
            base_points: 670.0,
            spell_level: 1,
            variance: 1.0,
            pvp_mult: 1.0,
            chain_amp: 1.0,
            target: [6, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// Toofbreaker's chance on hit (ItemEffect 238089, trigger type 2, no rate and no cooldown
/// stated): "Bash the target, causing 42 Physical damage. Deals 2 times as much damage if the
/// target is facing you." The row is its own trigger, as a reference chance on hit weapon's is.
fn toofbreak() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 866009: Attributes_0 262144 and Attributes_15 8192.
    attr[0] = 262_144;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_320_269,
        name: "Toofbreak".to_string(),
        // SpellMisc 866009: SchoolMask 1, Physical.
        school: 1,
        attr,
        // SpellMisc 866009: RangeIndex 6, SpellRange's 100 yards.
        max_range: 100.0,
        // SpellCooldowns 101719: RecoveryTime 100. A proc's spell has no cooldown of its own
        // here (`resolve_spell::proc`), so nothing reads it.
        cooldown_ms: 100,
        // SpellCategories 189061: melee.
        defense_type: 2,
        effects: vec![
            // SpellEffect 1354774: School Damage (2) of 42 to the target (6), with no variance
            // and no spell power or attack power coefficient.
            Effect {
                id: 1_354_774,
                spell_id: 1_320_269,
                index: 0,
                effect_type: 2,
                base_points: 42.0,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                target: [6, 0],
                ..Effect::default()
            },
            // SpellEffect 1354775: a Dummy (3) with base points 2 and no target: the "2 times
            // as much damage" to a target facing the wearer, which the server applies and
            // preparation restates (`forever_effect_items::FACING_DAMAGE_ITEMS`).
            Effect {
                id: 1_354_775,
                spell_id: 1_320_269,
                index: 1,
                effect_type: 3,
                base_points: 2.0,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                ..Effect::default()
            },
        ],
        ..Spell::default()
    }
}

/// `ATTR_EX_15` bit 13, which both of Dreadfrost Saber's rows carry (SpellMisc `Attributes_15`
/// 8192), as Fiery Plate Gauntlets' two rows do.
const ATTR_15_BIT_13: u32 = 0x2000;

/// Dreadfrost Saber's equip spell (ItemEffect 234011, trigger type 1, on equip): "Adds 1 Frost
/// damage to your melee attacks." The same shape as Fiery Plate Gauntlets' pinned row 7721: an
/// aura on the wearer that casts another spell on a hit.
fn dreadfrost_saber_trigger() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 842335: Attributes_0 448 (a passive aura) and Attributes_15 8192, both row
    // 7721's own.
    attr[0] = 448;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_294_939,
        name: "Dreadfrost Saber".to_string(),
        // SpellMisc 842335: SchoolMask 1, the aura's own. The damage is the other row's.
        school: 1,
        attr,
        // SpellAuraOptions 248286: ProcChance 100, ProcTypeMask 20 (melee swings and melee
        // abilities dealt, as row 7721) and, in the second word, 32: the main hand's hits only,
        // as Iceblade Hacker's and Warblade of Caer Darrow's "Melee attacks with this weapon"
        // (pinned rows 1298413 and 1298500) and Bloodthrill's "Main Hand melee attacks".
        proc_chance: 100,
        proc_flags: [20, 32],
        // A chance of 100 beside a tooltip that states none: the aura fires whenever its
        // condition is met (`proc_chance_source::ALWAYS`, as the importer wrote for row 7721).
        proc_chance_source: 2,
        // SpellEffect 1316647: Apply Aura (6) of Proc Trigger Spell (42) on the caster, base
        // points 1 (the tooltip's "$s1"), triggering 1294940.
        effects: vec![Effect {
            id: 1_316_647,
            spell_id: 1_294_939,
            index: 0,
            effect_type: 6,
            aura: 42,
            base_points: 1.0,
            pvp_mult: 1.0,
            trigger_id: 1_294_940,
            chain_amp: 1.0,
            target: [1, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// The spell Dreadfrost Saber's aura casts: "Deals 1 Frost Damage." The same shape as Fiery
/// Plate Gauntlets' Fire Strike (pinned row 7714).
fn dreadfrost_saber_damage() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 842336: Attributes_15 8192 and nothing else.
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_294_940,
        name: "Dreadfrost Saber".to_string(),
        // SpellMisc 842336: SchoolMask 16, Frost.
        school: 16,
        attr,
        // SpellMisc 842336: RangeIndex 11, SpellRange's 15 yards.
        max_range: 15.0,
        // SpellCategories 188896: magic.
        defense_type: 1,
        // SpellEffect 1316648: School Damage (2) of 1 to the target (6), with no variance and no
        // spell power or attack power coefficient.
        effects: vec![Effect {
            id: 1_316_648,
            spell_id: 1_294_940,
            index: 0,
            effect_type: 2,
            base_points: 1.0,
            pvp_mult: 1.0,
            chain_amp: 1.0,
            target: [6, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// Bigger Rock on Bigger Stick's (ItemEffect 236115) and Rock on Stick's (236700) chance on hit:
/// "Bash the target in the face, causing N Physical damage every 2 sec for 20 sec." Its
/// SpellEffect row is encrypted, so the effect is the tooltip's: a Periodic Damage aura of N
/// every 2 sec for 20 sec, with no coefficient.
fn rock_to_the_face(id: i32, name: &str, effect_id: i32, tick: f64) -> Spell {
    let mut attr = [0; 17];
    attr[8] = PERIODIC_CAN_CRIT;
    Spell {
        id,
        name: name.to_string(),
        // Tooltip: Physical damage.
        school: 1,
        attr,
        // Tooltip: for 20 sec.
        duration_ms: 20_000,
        // SpellCategories 187338 and 187341: melee, mechanic 15 (bleed).
        defense_type: 2,
        mechanic: 15,
        effects: vec![Effect {
            id: effect_id,
            spell_id: id,
            index: 0,
            effect_type: 6,
            aura: 3,
            base_points: tick,
            period_ms: 2000,
            pvp_mult: 1.0,
            chain_amp: 1.0,
            target: [6, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// Maw of Min'loth's equip spell (ItemEffect 234017, trigger type 1, on equip): "When struck in
/// melee combat, has a 10% chance of stealing 40 life from the target enemy." The same shape as
/// Skullflame Shield's Drain Life (pinned row 18815): an aura on the wearer that casts a leech on
/// the attacker when a melee hit lands on the wearer.
fn maw_of_minloth_trigger() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 842470: Attributes_0 64 (a passive), row 18815's own, and nothing else.
    attr[0] = 64;
    Spell {
        id: 1_295_064,
        name: "Maw of Min'loth".to_string(),
        // SpellMisc 842470: SchoolMask 1, the aura's own. The leech is the other row's.
        school: 1,
        attr,
        // SpellAuraOptions 247408: ProcChance 10 (the tooltip's 10%), ProcCategoryRecovery 3000
        // (the tooltip's 3s cooldown) and ProcTypeMask 40: melee swings and melee abilities
        // taken, row 18815's own mask.
        proc_chance: 10,
        proc_flags: [40, 0],
        icd_ms: 3000,
        // The chance column is the roll (`proc_chance_source::COLUMN`, the default).
        // SpellEffect 1316865: Apply Aura (6) of Proc Trigger Spell (42) on the caster, base
        // points 0, triggering 1295065.
        ref_ids: vec![1_295_065],
        effects: vec![Effect {
            id: 1_316_865,
            spell_id: 1_295_064,
            index: 0,
            effect_type: 6,
            aura: 42,
            pvp_mult: 1.0,
            trigger_id: 1_295_065,
            chain_amp: 1.0,
            target: [1, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// The spell Maw of Min'loth's aura casts: a Health Leech of 40. The same shape as Skullflame
/// Shield's pinned row 18817, in the Physical school on the melee table where that one is Shadow
/// on the magic table.
fn maw_of_minloth_leech() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 842471: Attributes_0 262160 and Attributes_15 8192.
    attr[0] = 262_160;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_295_065,
        name: "Maw of Min'loth".to_string(),
        // SpellMisc 842471: SchoolMask 1, Physical.
        school: 1,
        attr,
        // SpellMisc 842471: RangeIndex 11, SpellRange's 15 yards.
        max_range: 15.0,
        // SpellCategories 184098: melee.
        defense_type: 2,
        // SpellEffect 1316866: Health Leech (9) of 40 from the target (6), with no variance and
        // no spell power or attack power coefficient; EffectAmplitude 1, the share of the damage
        // that heals the wearer.
        effects: vec![Effect {
            id: 1_316_866,
            spell_id: 1_295_065,
            index: 0,
            effect_type: 9,
            base_points: 40.0,
            pvp_mult: 1.0,
            amplitude: 1.0,
            chain_amp: 1.0,
            target: [6, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// Farraki Kris's equip spell (ItemEffect 233957, trigger type 1, on equip): "Chance on harmful
/// spell cast to afflict the target with a draining ritual, leeching 19 health every 2 sec for 6
/// sec. (100ms cooldown)". An aura on the wearer that casts Blood Sacrifice on the target of a
/// harmful spell the wearer casts, as Searing Dagger's Sear (pinned row 1291568) does.
fn blood_sacrifice_trigger() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 842034: Attributes_0 65984 (a passive aura) and Attributes_15 8192.
    attr[0] = 65_984;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_294_644,
        name: "Blood Sacrifice".to_string(),
        // SpellMisc 842034: SchoolMask 32, Shadow, the aura's own. The leech is the other row's.
        school: 32,
        attr,
        // SpellLevels 152201: SpellLevel 20.
        spell_level: 20,
        // SpellAuraOptions 246039: ProcChance 100, ProcCategoryRecovery 100 (the tooltip's 100ms
        // cooldown) and ProcTypeMask 65536, harmful spells dealt. The tooltip's "Chance" is read
        // as the row states it: the aura fires on every harmful spell its recovery allows
        // (`proc_chance_source::ALWAYS`; docs/mechanics.md).
        proc_chance: 100,
        proc_chance_source: 2,
        proc_flags: [65_536, 0],
        icd_ms: 100,
        // SpellEffect 1316123: Apply Aura (6) of Proc Trigger Spell (42) on the caster, base
        // points 0 and variance 0.01, triggering 1294645.
        ref_ids: vec![1_294_645],
        effects: vec![Effect {
            id: 1_316_123,
            spell_id: 1_294_644,
            index: 0,
            effect_type: 6,
            aura: 42,
            variance: 0.01,
            pvp_mult: 1.0,
            amplitude: 1.0,
            trigger_id: 1_294_645,
            chain_amp: 1.0,
            target: [1, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// The spell Farraki Kris's aura casts: a Periodic Leech of 19 every 2 sec for 6 sec, Shadow, on
/// the magic table. Its row has no SpellAuraOptions, so the aura does not stack (CumulativeAura
/// 0): a second cast while one ticks refreshes it.
fn blood_sacrifice() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 842035: every attribute word the client sets.
    attr[0] = 151_060_480;
    attr[1] = 32;
    attr[2] = 540_672;
    attr[5] = 393_224;
    attr[6] = 4096;
    attr[8] = 32;
    attr[9] = 2048;
    attr[10] = 4_194_304;
    attr[11] = 67_108_864;
    attr[13] = 2;
    attr[14] = 16;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_294_645,
        name: "Blood Sacrifice".to_string(),
        // SpellMisc 842035: SchoolMask 32, Shadow.
        school: 32,
        attr,
        // SpellLevels 152202: SpellLevel 20.
        spell_level: 20,
        // SpellMisc 842035: DurationIndex 32, SpellDuration's 6000 ms.
        duration_ms: 6000,
        // SpellMisc 842035: RangeIndex 6, SpellRange's 100 yards.
        max_range: 100.0,
        // SpellCategories 183947: magic defense, magic dispel.
        defense_type: 1,
        dispel_type: 1,
        // SpellEffect 1316124: Apply Aura (6) of Periodic Leech (53) of 19 every 2000 ms on the
        // target (6), with no variance and no spell power or attack power coefficient;
        // EffectAmplitude 1, the share of the damage that heals the wearer.
        effects: vec![Effect {
            id: 1_316_124,
            spell_id: 1_294_645,
            index: 0,
            effect_type: 6,
            aura: 53,
            base_points: 19.0,
            period_ms: 2000,
            pvp_mult: 1.0,
            amplitude: 1.0,
            chain_amp: 1.0,
            target: [6, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// `ATTR_EX_1` bit 28, which Shield Spike's row carries (SpellMisc `Attributes_1` 268435456).
const ATTR_1_BIT_28: u32 = 0x1000_0000;

/// Zealot Plate's equip spell (ItemEffect 233963, trigger type 1, on equip): "When struck in
/// combat, has a chance to energize you for 66 to 110 mana. This effect cannot occur more than
/// once every 15 sec. (15s cooldown)" A passive aura on the wearer that casts Zealotry.
fn zealot_plate_trigger() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 842058: Attributes_0 64 (a passive) and Attributes_15 8192.
    attr[0] = 64;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_294_668,
        name: "Proc Self Energize 88".to_string(),
        // SpellMisc 842058: SchoolMask 1.
        school: 1,
        attr,
        // SpellAuraOptions 246043: ProcChance 100, ProcCategoryRecovery 15000 (the tooltip's 15s
        // cooldown) and ProcTypeMask 40 (melee swings and melee abilities taken). The tooltip's
        // "a chance" is read literally as the rate (the owner's decision of 13 November 2026): a
        // 100 is every qualifying hit, gated by the 15 sec recovery.
        proc_chance: 100,
        proc_flags: [40, 0],
        icd_ms: 15_000,
        // SpellEffect 1316157: Apply Aura (6) of Proc Trigger Spell (42) on the caster, base
        // points 1, triggering 1294666.
        ref_ids: vec![1_294_666],
        effects: vec![Effect {
            id: 1_316_157,
            spell_id: 1_294_668,
            index: 0,
            effect_type: 6,
            aura: 42,
            base_points: 1.0,
            pvp_mult: 1.0,
            trigger_id: 1_294_666,
            chain_amp: 1.0,
            target: [1, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// The spell Zealot Plate's aura casts, Zealotry: an Energize (30) of 88 with a variance of 0.5
/// (66 to 110) on the wearer, into mana (Misc 0).
fn zealot_plate_energize() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 842056: Attributes_0 65536 and Attributes_15 8192.
    attr[0] = 65_536;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_294_666,
        name: "Zealotry".to_string(),
        // SpellMisc 842056: SchoolMask 2, Holy.
        school: 2,
        attr,
        effects: vec![Effect {
            id: 1_316_155,
            spell_id: 1_294_666,
            index: 0,
            effect_type: 30,
            base_points: 88.0,
            variance: 0.5,
            pvp_mult: 1.0,
            chain_amp: 1.0,
            target: [1, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// Girdle of Extracted Answers' equip spell (ItemEffect 236443, trigger type 1, on equip): "Deals
/// 20 to 30 Physical damage every time you block." The same shape as the pinned Mithril Shield
/// Spike (9782): a Proc Trigger Damage (43) aura that deals its own amount, to the attacker, when
/// a melee hit the wearer takes is blocked.
fn shield_spike() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 855494: Attributes_0 64 (a passive), Attributes_1 268435456 and Attributes_15 8192.
    attr[0] = 64;
    attr[1] = ATTR_1_BIT_28;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_308_777,
        name: "Shield Spike".to_string(),
        // SpellMisc 855494: SchoolMask 1, Physical.
        school: 1,
        attr,
        // SpellCooldowns 100881: RecoveryTime 5000, the tooltip's "5 sec cooldown" (ItemEffect
        // 236443 states none of its own: -1). It is the spell's own cooldown, not a proc recovery
        // (SpellAuraOptions 247236 has no ProcCategoryRecovery); `forever_tank_procs` reads it as
        // the proc's cooldown.
        cooldown_ms: 5000,
        // SpellAuraOptions 247236: ProcChance 100 and ProcTypeMask 40. The tooltip's "every time
        // you block" names the outcome the mask has no bit for, which `ProcHint` carries.
        proc_chance: 100,
        proc_flags: [40, 0],
        proc_hint: 32,
        // SpellEffect 1337499: Apply Aura (6) of Proc Trigger Damage (43) of 25 with a variance of
        // 0.4 (20 to 30) on the caster, with no coefficient.
        effects: vec![Effect {
            id: 1_337_499,
            spell_id: 1_308_777,
            index: 0,
            effect_type: 6,
            aura: 43,
            base_points: 25.0,
            variance: f64::from(0.4_f32),
            pvp_mult: 1.0,
            chain_amp: 1.0,
            target: [1, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// Soulrip Staff's equip spell (ItemEffect 236138, trigger type 1, on equip): "Chance on harmful
/// spell cast to deal 82 to 114 Shadow damage to the target and drain 98 Mana. Deals 3 times as
/// much damage to Undead. (1s cooldown)". An aura on the wearer that casts Soulrip on the target
/// of a harmful spell the wearer casts, as Farraki Kris's Blood Sacrifice does.
fn soulrip_trigger() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 854001: Attributes_0 448 (a passive aura) and Attributes_15 8192.
    attr[0] = 448;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_307_315,
        name: "Soulrip".to_string(),
        // SpellMisc 854001: SchoolMask 1, the aura's own. The damage is the other row's.
        school: 1,
        attr,
        // SpellAuraOptions 247143: ProcChance 100, ProcCategoryRecovery 1000 (the tooltip's 1s
        // cooldown) and ProcTypeMask 65536, harmful spells dealt. The tooltip's "Chance" is read
        // as the row states it, as Farraki Kris's is: the aura fires on every harmful spell its
        // recovery allows (`proc_chance_source::ALWAYS`; docs/mechanics.md).
        proc_chance: 100,
        proc_chance_source: 2,
        proc_flags: [65_536, 0],
        icd_ms: 1000,
        // SpellEffect 1335244: Apply Aura (6) of Proc Trigger Spell (42) on the caster, base
        // points 0, triggering 1307288.
        ref_ids: vec![1_307_288],
        effects: vec![Effect {
            id: 1_335_244,
            spell_id: 1_307_315,
            index: 0,
            effect_type: 6,
            aura: 42,
            pvp_mult: 1.0,
            trigger_id: 1_307_288,
            chain_amp: 1.0,
            target: [1, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// The spell Soulrip Staff's aura casts: a Shadow hit of 98, variance 0.33 (the tooltip's 82 to
/// 114), on the magic table, tripled against Undead, and a drain of 98 mana from the target.
fn soulrip() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 853976: Attributes_0 262144, Attributes_2 4096 and Attributes_15 8192.
    attr[0] = 262_144;
    attr[2] = 4096;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_307_288,
        name: "Soulrip".to_string(),
        // SpellMisc 853976: SchoolMask 32, Shadow.
        school: 32,
        // SpellMisc 853976: Speed 35, the missile's travel speed.
        speed: 35.0,
        attr,
        // SpellLevels 153061: SpellLevel 60.
        spell_level: 60,
        // SpellMisc 853976: RangeIndex 6, SpellRange's 100 yards.
        max_range: 100.0,
        // SpellCategories 186865: magic.
        defense_type: 1,
        effects: vec![
            // SpellEffect 1335208: School Damage (2) of 98 to the target (6), variance 0.33, with
            // no spell power or attack power coefficient.
            Effect {
                id: 1_335_208,
                spell_id: 1_307_288,
                index: 0,
                effect_type: 2,
                base_points: 98.0,
                spell_level: 60,
                variance: 0.33,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                target: [6, 0],
                ..Effect::default()
            },
            // SpellEffect 1335209: a Dummy (3) with base points 3 on the target (6): the "3 times
            // as much damage" to Undead, which the server applies and preparation restates
            // (`forever_effect_items::CREATURE_TYPE_DAMAGE_ITEMS`).
            Effect {
                id: 1_335_209,
                spell_id: 1_307_288,
                index: 1,
                effect_type: 3,
                base_points: 3.0,
                spell_level: 60,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                target: [6, 0],
                ..Effect::default()
            },
            // SpellEffect 1335237: Power Drain (8) of 98 mana (misc 0) from the target (6),
            // EffectAmplitude 1. A target here has no mana bar, so it drains nothing.
            Effect {
                id: 1_335_237,
                spell_id: 1_307_288,
                index: 2,
                effect_type: 8,
                base_points: 98.0,
                spell_level: 60,
                pvp_mult: 1.0,
                amplitude: 1.0,
                chain_amp: 1.0,
                target: [6, 0],
                ..Effect::default()
            },
        ],
        ..Spell::default()
    }
}

/// Yjn'raathma, Sword of the Still Wind's chance on hit (ItemEffect 236126, trigger type 2, no rate
/// and no cooldown stated): "Blasts a target for 84 Frost damage. In Snowy areas, also deals an
/// additional 1 to 167 Fire damage." The row is its own trigger, a Frost hit on the magic table.
/// The Fire has no effect in the row (the server adds it in a snowy area), and no fight here is in
/// one, so it is never dealt.
fn yjnraathma() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 853618: Attributes_3 0x40030000 (suppress caster and target procs, and bit 30),
    // Attributes_4 0x800000 (suppress weapon procs), Attributes_9 32768, Attributes_13 33554432
    // and Attributes_15 8192.
    attr[3] = 0x4003_0000;
    attr[4] = 0x0080_0000;
    attr[9] = 32_768;
    attr[13] = 33_554_432;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_306_933,
        name: "Yjn'raathma, Sword of the Still Wind".to_string(),
        // SpellMisc 853618: SchoolMask 16, Frost.
        school: 16,
        // SpellMisc 853618: Speed 30, the missile's travel speed.
        speed: 30.0,
        attr,
        // SpellMisc 853618: RangeIndex 6, SpellRange's 100 yards. SpellLevels 153009: SpellLevel
        // 0.
        max_range: 100.0,
        // SpellCategories 186749: magic.
        defense_type: 1,
        // SpellEffect 1334573: School Damage (2) of 84 to the target (6), with no variance and no
        // spell power or attack power coefficient.
        effects: vec![Effect {
            id: 1_334_573,
            spell_id: 1_306_933,
            index: 0,
            effect_type: 2,
            base_points: 84.0,
            pvp_mult: 1.0,
            chain_amp: 1.0,
            target: [6, 0],
            ..Effect::default()
        }],
        ..Spell::default()
    }
}

/// Amalgamation Splitter, Forever client 1.60.1.71542. ItemEffect 236419 triggers Split on
/// hit, with no cooldown. The spell is its own trigger. The second aura supplies the frontal
/// multiplier, applied by preparation before the fight.
fn split() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 855179, SpellDuration 28, SpellRange 6.
    attr[0] = 262_144;
    attr[8] = PERIODIC_CAN_CRIT | 4096;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_308_463,
        name: "Split".to_string(),
        school: 32,
        attr,
        duration_ms: 5000,
        max_range: 100.0,
        // SpellCategories 187057 and SpellLevels 153119.
        defense_type: 1,
        spell_level: 50,
        // SpellAuraOptions 247217 gives no rate for the weapon.
        proc_chance: 101,
        proc_chance_source: 2,
        effects: vec![
            Effect {
                id: 1_336_980,
                spell_id: 1_308_463,
                index: 0,
                effect_type: 6,
                aura: 3,
                base_points: 14.0,
                period_ms: 1000,
                spell_level: 50,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                target: [6, 0],
                ..Effect::default()
            },
            Effect {
                id: 1_336_981,
                spell_id: 1_308_463,
                index: 1,
                effect_type: 6,
                aura: 4,
                base_points: 3.0,
                spell_level: 50,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                target: [6, 0],
                ..Effect::default()
            },
        ],
        ..Spell::default()
    }
}

/// Secare'alas, Edge of Shattering Skies' chance on hit (ItemEffect 236225, trigger type 2, no rate
/// and no cooldown stated): "Deal 51 to 71 Nature damage to the target. Deals 3 times as much
/// damage to Dragonkin and Winged enemies." The row is its own trigger, a Nature hit on the magic
/// table, in Soulrip's attributes.
fn skyshatter() -> Spell {
    let mut attr = [0; 17];
    // SpellMisc 854369: Attributes_0 262144, Attributes_2 4096 and Attributes_15 8192.
    attr[0] = 262_144;
    attr[2] = 4096;
    attr[15] = ATTR_15_BIT_13;
    Spell {
        id: 1_307_696,
        name: "Skyshatter".to_string(),
        // SpellMisc 854369: SchoolMask 8, Nature.
        school: 8,
        attr,
        // SpellLevels 153085: SpellLevel 60.
        spell_level: 60,
        // SpellMisc 854369: RangeIndex 6, SpellRange's 100 yards.
        max_range: 100.0,
        // SpellCategories 186956: magic.
        defense_type: 1,
        effects: vec![
            // SpellEffect 1335900: School Damage (2) of 61 to the target (6), variance 0.33 (50.9
            // to 71.1, the tooltip's 51 to 71), with no spell power or attack power coefficient.
            Effect {
                id: 1_335_900,
                spell_id: 1_307_696,
                index: 0,
                effect_type: 2,
                base_points: 61.0,
                spell_level: 60,
                variance: 0.33,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                target: [6, 0],
                ..Effect::default()
            },
            // SpellEffect 1335901: a Dummy (3) with base points 3 on the target (6): the "3 times
            // as much damage" to Dragonkin, which the server applies and preparation restates
            // (`forever_effect_items::CREATURE_TYPE_DAMAGE_ITEMS`). "Winged" is no creature type
            // a request names.
            Effect {
                id: 1_335_901,
                spell_id: 1_307_696,
                index: 1,
                effect_type: 3,
                base_points: 3.0,
                spell_level: 60,
                pvp_mult: 1.0,
                chain_amp: 1.0,
                target: [6, 0],
                ..Effect::default()
            },
        ],
        ..Spell::default()
    }
}
