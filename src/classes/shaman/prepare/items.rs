//! Go `sim/shaman/item_sets.go` and `items.go`: the Shaman's item sets and the item effects it
//! registers, Go's `core.NewItemSet` and `core.NewItemEffect` calls.
//!
//! Most bonuses are totem radius or healing, neither modelled (master applies none either).

use std::rc::Rc;

use crate::prepare::aura_helpers::{CallbackMask, HitOutcome, ProcTrigger};
use crate::prepare::character::{cooldown_type, MajorCooldown};
use crate::prepare::client_set_effects::ELEMENTAL;
use crate::prepare::env::Environment;
use crate::prepare::item_sets::{ClientItemSet, ItemSet};
use crate::prepare::sim::{AuraConfig, AuraId, Cooldown, Rules, Sim, UnitId, MILLISECOND, SECOND};
use crate::prepare::spell::{school, CastConfig, ProcMask, SpellConfig, SpellFlag};
use crate::prepare::spell_mod::{SpellModConfig, SpellModType};
use crate::prepare::spelldata::must_find;
use crate::prepare::stats::{Stat, Stats};

use super::spells::spell_action;
use super::{masks, Shaman};

/// The Shaman's sets: Go's `core.NewItemSet` calls.
pub(crate) static ITEM_SETS: &[ItemSet] = &[
    ItemSet {
        id: 0,
        name: "The Five Thunders",
        alternative_name: "",
        bonuses: &[
            (2, five_thunders_2),
            (3, five_thunders_3),
            (4, five_thunders_4),
            (5, no_bonus),
            (6, five_thunders_6),
        ],
        required_profession: "",
    },
    ItemSet {
        id: 0,
        name: "The Earthfury",
        alternative_name: "",
        bonuses: &[(3, no_bonus), (5, no_bonus), (8, no_bonus)],
        required_profession: "",
    },
    ItemSet {
        id: 0,
        name: "The Ten Storms",
        alternative_name: "",
        bonuses: &[(3, no_bonus), (5, ten_storms_5), (8, no_bonus)],
        required_profession: "",
    },
    ItemSet {
        id: 0,
        name: "Stormcaller's Garb",
        alternative_name: "",
        bonuses: &[(3, stormcallers_garb_3), (5, no_bonus)],
        required_profession: "",
    },
    ItemSet {
        id: 0,
        name: "Gift of the Gathering Storm",
        alternative_name: "",
        bonuses: &[(3, gathering_storm_3)],
        required_profession: "",
    },
    // PvP sets: +40 Attack Power, +2% crit on Shock spells at 4 pieces, +20 Stamina.
    ItemSet {
        id: 0,
        name: "Champion's Earthshaker",
        alternative_name: "",
        bonuses: &[(2, pvp_attack_power), (4, pvp_shock_crit), (6, pvp_stamina)],
        required_profession: "",
    },
    ItemSet {
        id: 0,
        name: "Champion's Stormcaller",
        alternative_name: "",
        bonuses: &[(2, pvp_attack_power), (4, pvp_shock_crit), (6, pvp_stamina)],
        required_profession: "",
    },
    ItemSet {
        id: 0,
        name: "Warlord's Earthshaker",
        alternative_name: "",
        bonuses: &[(2, pvp_stamina), (4, pvp_shock_crit), (6, pvp_attack_power)],
        required_profession: "",
    },
];

/// A bonus Go leaves empty.
fn no_bonus(_env: &mut Environment, _aura: AuraId) {}

/// +8 All Resistances.
fn five_thunders_2(env: &mut Environment, aura: AuraId) {
    env.sim.attach_stats_buff(
        aura,
        Stats::from_pairs(&[
            (Stat::ArcaneResistance, 8.0),
            (Stat::FireResistance, 8.0),
            (Stat::FrostResistance, 8.0),
            (Stat::NatureResistance, 8.0),
            (Stat::ShadowResistance, 8.0),
        ]),
    );
}

/// Restores 8 mana per 5 sec.
fn five_thunders_3(env: &mut Environment, aura: AuraId) {
    env.sim.attach_stat_buff(aura, Stat::MP5, 8.0);
}

/// 4% chance on spell cast to increase damage and healing by up to 65 for 10 sec.
fn five_thunders_4(env: &mut Environment, aura: AuraId) {
    let unit = env.player;
    let sim = &mut env.sim;
    sim.new_temporary_stats_aura(
        unit,
        "The Furious Storm",
        &spell_action(27775),
        Stats::from_pairs(&[(Stat::SpellDamage, 65.0), (Stat::HealingPower, 65.0)]),
        10 * SECOND,
    );
    sim.attach_proc_trigger(
        aura,
        &ProcTrigger {
            action_id: spell_action(450626),
            name: "Item - The Furious Storm Proc (Spell Cast)".to_string(),
            callback: CallbackMask::ON_CAST_COMPLETE,
            proc_mask: ProcMask(ProcMask::SPELL_DAMAGE.0 | ProcMask::SPELL_HEALING.0),
            proc_chance: 0.04,
            ..ProcTrigger::default()
        },
    );
}

/// +23 damage and healing done by magical spells and effects.
fn five_thunders_6(env: &mut Environment, aura: AuraId) {
    env.sim.attach_stats_buff(
        aura,
        Stats::from_pairs(&[(Stat::SpellDamage, 23.0), (Stat::HealingPower, 23.0)]),
    );
}

/// Improves your chance to get a critical strike with Nature spells by 3%.
fn ten_storms_5(env: &mut Environment, aura: AuraId) {
    env.sim.attach_spell_mod(
        aura,
        SpellModConfig {
            kind: SpellModType::BonusCritPercent,
            school: school::NATURE,
            float_value: 3.0,
            ..SpellModConfig::default()
        },
    );
}

/// Lightning Bolt, Chain Lightning and Shock hits have a 20% chance to grant up to 50 Nature
/// damage for 8 sec.
fn stormcallers_garb_3(env: &mut Environment, aura: AuraId) {
    let unit = env.player;
    let sim = &mut env.sim;
    sim.new_temporary_stats_aura(
        unit,
        "Stormcaller's Wrath",
        &spell_action(26121),
        Stats::from_pairs(&[(Stat::NatureDamage, 50.0)]),
        8 * SECOND,
    );
    sim.attach_proc_trigger(
        aura,
        &ProcTrigger {
            name: "Stormcaller Spelldamage Bonus".to_string(),
            callback: CallbackMask::ON_SPELL_HIT_DEALT,
            outcome: HitOutcome::LANDED,
            class_spell_mask: masks::LIGHTNING_BOLT
                | masks::CHAIN_LIGHTNING
                | masks::OVERLOAD
                | masks::SHOCK,
            // Master's overloads share the Lightning Bolt / Chain Lightning spell code.
            can_proc_from_procs: true,
            proc_chance: 0.20,
            ..ProcTrigger::default()
        },
    );
}

/// Increases the chain target damage multiplier of your Chain Lightning spell by 5%.
fn gathering_storm_3(env: &mut Environment, aura: AuraId) {
    let bonus = env
        .agent
        .as_any_mut()
        .and_then(|agent| agent.downcast_mut::<Shaman>())
        .expect("a Shaman set bonus applies to a Shaman")
        .chain_lightning_bounce_bonus;
    let sim = &mut env.sim;
    // AttachAdditivePseudoStatBuff(&shaman.ChainLightningBounceBonus, 0.05)
    sim.apply_on_gain(
        aura,
        Rc::new(move |sim: &mut Sim, _| sim.set_state(bonus, sim.state(bonus) + 0.05)),
    );
    sim.apply_on_expire(
        aura,
        Rc::new(move |sim: &mut Sim, _| sim.set_state(bonus, sim.state(bonus) - 0.05)),
    );
    if sim.aura(aura).active {
        sim.set_state(bonus, sim.state(bonus) + 0.05);
    }
}

fn pvp_attack_power(env: &mut Environment, aura: AuraId) {
    env.sim.attach_stats_buff(
        aura,
        Stats::from_pairs(&[(Stat::AttackPower, 40.0), (Stat::RangedAttackPower, 40.0)]),
    );
}

fn pvp_shock_crit(env: &mut Environment, aura: AuraId) {
    env.sim.attach_spell_mod(
        aura,
        SpellModConfig {
            kind: SpellModType::BonusCritPercent,
            class_mask: masks::SHOCK,
            float_value: 2.0,
            ..SpellModConfig::default()
        },
    );
}

fn pvp_stamina(env: &mut Environment, aura: AuraId) {
    env.sim.attach_stat_buff(aura, Stat::Stamina, 20.0);
}

/// The totems the shaman package registers whose effect needs nothing of a shaman (Go
/// `core.NewItemEffect` over `agent.GetCharacter()`): Totem of the Storm (23199) and Totem of
/// Thunder (228176). A character of another class wears them as well, and their spell mods find
/// spells by class mask alone. Under Forever's rules Totem of Rage answers here too, and Rage of
/// the Storm for a Shaman. Answers whether the item is one of them.
pub(crate) fn apply_agentless_totem_effect(sim: &mut Sim, unit: UnitId, item: i32) -> bool {
    match item {
        23199 => {
            totem_of_the_storm(sim, unit);
            true
        }
        228176 => {
            totem_of_thunder(sim, unit);
            true
        }
        TOTEM_OF_RAGE if sim.rules == Rules::Forever => {
            totem_of_rage(sim, unit);
            true
        }
        TOTEM_OF_TIDES if sim.rules == Rules::Forever => {
            totem_of_tides(sim, unit);
            true
        }
        RAGE_OF_THE_STORM
            if sim.rules == Rules::Forever && rage_of_the_storm_applies(sim, unit) =>
        {
            rage_of_the_storm(sim, unit);
            true
        }
        _ => false,
    }
}

/// Totem of Rage (22395), which the Go reference has neither a row nor an effect for, so only
/// Forever's rules register it.
pub(crate) const TOTEM_OF_RAGE: i32 = 22395;

/// Totem of Tides (22345), Isalien's totem, which the Go reference has neither a row nor an
/// effect for, so only Forever's rules register it (its row is a client item row).
pub(crate) const TOTEM_OF_TIDES: i32 = 22345;

/// Totem of Tides under Forever's rules: "Equip: Reduces the Mana cost of Riptide by 5%."
/// (Wowhead's Forever tooltip, 1 December 2026). The live client's equip spell (27797,
/// ItemEffect 103193; wago.tools `product=wowf`, client 1.60.1.71139):
///
/// - SpellEffect 704732: `A_ADD_PCT_MODIFIER` (108) of -5 on `SPELLMOD_COST` (misc 14), class
///   mask words 0, 0, 16, 0, the bit every rank of Riptide (408521, 1239242, 1239243) carries.
///
/// So Riptide's mana cost takes -5% in the additive cost percentage, as Moonglow's does a
/// Druid's spells. A character without Riptide gains nothing.
fn totem_of_tides(sim: &mut Sim, unit: UnitId) {
    sim.add_static_mod(
        unit,
        SpellModConfig {
            kind: SpellModType::PowerCostPctAdd,
            class_mask: masks::RIPTIDE,
            float_value: -0.05,
            ..SpellModConfig::default()
        },
    );
}

/// Rage of the Storm (280604), the Enhancement Shaman's two-hand mace. The Go reference has its
/// row and no effect for it, so only Forever's rules register one.
pub(crate) const RAGE_OF_THE_STORM: i32 = 280604;

/// Whether the shaman package registers an effect for the item on this character under Forever's
/// rules alone.
pub(crate) fn forever_item(sim: &Sim, unit: UnitId, item: i32) -> bool {
    item == TOTEM_OF_RAGE
        || item == TOTEM_OF_TIDES
        || (item == RAGE_OF_THE_STORM && rage_of_the_storm_applies(sim, unit))
}

/// Whether Rage of the Storm's equip effect is registered for this character. The weapon has no
/// class restriction and its effect names a Shaman spell, so only a Shaman has one. The mod is a
/// fixed one, which an item swap that takes the mace off or puts it on cannot follow: a request
/// whose swap moves the mace prepares without the effect, as every request did before it was
/// modelled.
fn rage_of_the_storm_applies(sim: &Sim, unit: UnitId) -> bool {
    if sim.character(unit).class != "ClassShaman" {
        return false;
    }
    !sim.item_swap(unit).is_some_and(|swap| {
        swap.slots.iter().any(|&slot| {
            swap.original_equip[slot].id == RAGE_OF_THE_STORM
                || swap.swap_equip[slot].id == RAGE_OF_THE_STORM
        })
    })
}

/// Rage of the Storm under Forever's rules: "Equip: Increases the damage dealt by your Stormstrike
/// ability by 10%." (Wowhead's Forever tooltip, 11 November 2026). Its equip spell, Rage of Earth
/// (1309422, ItemEffect 236558), is not in the pinned store; the live client's one effect is
/// readable (wago.tools `product=wowf`, client 1.60.1.70888, 11 November 2026):
///
/// - SpellEffect 1338404: `A_ADD_PCT_MODIFIER` (108) of 10 on `SPELLMOD_DAMAGE` (misc 0), class
///   mask words 0, 16, 5120, 0. Stormstrike (17364) is the one row of the pinned store that
///   carries any of those bits (word 1, 16).
///
/// So both of Stormstrike's weapon hits take 0.10 in the additive damage modifier, where Totem of
/// Rage's percentage of the same aura goes.
fn rage_of_the_storm(sim: &mut Sim, unit: UnitId) {
    sim.add_static_mod(
        unit,
        SpellModConfig {
            kind: SpellModType::DamageDoneFlat,
            class_mask: masks::STORMSTRIKE_DAMAGE,
            float_value: 0.10,
            ..SpellModConfig::default()
        },
    );
}

/// Totem of Rage under Forever's rules: "Equip: Increases the damage of your Shock spells by 2%."
/// (Wowhead's Forever tooltip, 11 November 2026). Its equip spell, Increased Shock Damage (27859,
/// ItemEffect 102980), is not in the pinned store; the live client's two effects are readable
/// (wago.tools `product=wowf`, 11 November 2026):
///
/// - SpellEffect 704622: `A_ADD_PCT_MODIFIER` (108) of 2 on `SPELLMOD_DAMAGE` (misc 0), class mask
///   word 0 0x90100000: Earth Shock (0x00100000), Flame Shock (0x10000000) and Frost Shock
///   (0x80000000), each rank's own bit in the pinned store.
/// - SpellEffect 1328150: the same aura of 2 on `SPELLMOD_DOT` (misc 22), class mask 0x10000000:
///   Flame Shock's damage over time.
///
/// So every shock's hit and Flame Shock's ticks take 2%, as a percent damage modifier the way the
/// talents' are here (Concussion's 16035 is `DamageDoneFlat` on its mask). Classic's row was a
/// flat 30 to the shocks' damage; the live one is the percentage.
fn totem_of_rage(sim: &mut Sim, unit: UnitId) {
    sim.add_static_mod(
        unit,
        SpellModConfig {
            kind: SpellModType::DamageDoneFlat,
            class_mask: masks::SHOCK,
            float_value: 0.02,
            ..SpellModConfig::default()
        },
    );
}

/// The shaman package's `core.NewItemEffect` calls.
pub(crate) fn apply_item_effect(sim: &mut Sim, unit: UnitId, item: i32) -> bool {
    if apply_agentless_totem_effect(sim, unit, item) {
        return true;
    }
    match item {
        19956 => {
            wushoolays_charm_of_spirits(sim, unit);
            true
        }
        _ => false,
    }
}

/// Totem of the Storm: +33 damage to Lightning Bolt and Chain Lightning.
fn totem_of_the_storm(sim: &mut Sim, unit: UnitId) {
    let aura = sim.register_aura(
        unit,
        AuraConfig {
            label: "Increased Lightning Damage".to_string(),
            ..AuraConfig::default()
        },
    );
    sim.attach_spell_mod(
        aura,
        SpellModConfig {
            kind: SpellModType::BaseDamageFlat,
            float_value: 33.0,
            class_mask: masks::LIGHTNING_BOLT | masks::CHAIN_LIGHTNING | masks::OVERLOAD,
            ..SpellModConfig::default()
        },
    );
    sim.make_permanent(aura);
}

/// Totem of Thunder: Equip: increases the critical strike chance of Lightning Bolt by 1% (461295:
/// `A_ADD_FLAT_MODIFIER` misc 7, crit chance, on class mask word 0 bit 0). Every Lightning Bolt
/// rank carries that bit, and so does each Lightning Overload row, so the overload's second bolt
/// takes the 1% too. Chain Lightning and its overload do not carry it.
fn totem_of_thunder(sim: &mut Sim, unit: UnitId) {
    let row = must_find(461295);
    let aura = sim.register_aura(
        unit,
        AuraConfig {
            label: "Totem of Thunder".to_string(),
            action_id: Some(spell_action(row.id)),
            ..AuraConfig::default()
        },
    );
    sim.attach_spell_mod(
        aura,
        SpellModConfig {
            kind: SpellModType::BonusCritPercent,
            float_value: row.effect_n(1).base_value(),
            class_mask: masks::LIGHTNING_BOLT | masks::LIGHTNING_BOLT_OVERLOAD,
            ..SpellModConfig::default()
        },
    );
    sim.make_permanent(aura);
}

/// Wushoolay's Charm of Spirits: Use: increases the damage dealt by your Lightning Shield spell
/// by 100% for 20 sec (24499). 3 min cooldown, 20 sec on the burst trinket category. The
/// client's mod is additive (aura 108), so it adds to Improved Lightning Shield.
fn wushoolays_charm_of_spirits(sim: &mut Sim, unit: UnitId) {
    let duration = 20 * SECOND;
    let aura = sim.register_aura(
        unit,
        AuraConfig {
            label: "Energized Shield".to_string(),
            action_id: Some(spell_action(24499)),
            duration,
            ..AuraConfig::default()
        },
    );
    sim.attach_spell_mod(
        aura,
        SpellModConfig {
            kind: SpellModType::DamageDoneFlat,
            float_value: 1.0,
            class_mask: masks::LIGHTNING_SHIELD,
            ..SpellModConfig::default()
        },
    );

    let timer = sim.new_timer(unit);
    let shared = sim.get_offensive_trinket_cd(unit);
    let spell = sim.register_spell(
        unit,
        SpellConfig {
            action_id: crate::contracts::prepared_v2::ActionId::item(19956),
            spell_school: school::NATURE,
            proc_mask: ProcMask::EMPTY,
            flags: SpellFlag::NO_ON_CAST_COMPLETE,
            cast: CastConfig {
                cd: Cooldown {
                    timer: Some(timer),
                    duration: 180 * SECOND,
                },
                shared_cd: Cooldown {
                    timer: Some(shared),
                    duration,
                },
                ..CastConfig::default()
            },
            ..SpellConfig::default()
        },
    );
    sim.add_major_cooldown(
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

/// The Spiritcaller's Rage (Enhancement, ItemSet 2110: Leggings 273932, Grips 273933, Spaulders
/// 273934, Treads 273935) and The Spiritcaller's Storm (Elemental, ItemSet 2111: Kilt 276538,
/// Gloves 276539, Mantle 276540, Boots 276541), the Shaman's damage Tier 1 of the Forever client,
/// which the reference does not register. The bonuses are the ItemSetSpell spells of
/// `data/spells.jsonl` (client 1.60.1.70425), beside the line the Wowhead Forever tooltips gave
/// them on 13 November 2026.
///
/// The Spiritcaller's Rage:
///
/// - (2) "Increases your attack speed and casting speed by 1%." Spell 1300957: a melee and ranged
///   haste aura (342) and a casting speed aura (65) of 1.
/// - (3) "Increases the radius of effect of your beneficial Air and Earth totems by 10 yds."
///   Spell 1301051: a radius mod (107, misc 6) of 10 on mask [0, 0, 0, 150994944] of family 11,
///   which is Stoneskin, Strength of Earth, Tremor Totem, Grounding Totem, Grace of Air, Nature
///   Resistance and Windwall. Applied with no effect: the engine places no one at a distance from
///   a totem (`shaman/prepare/totems.rs` holds no radius), so a party aura reaches the party
///   whatever its radius.
/// - (4) "+36 Attack Power against Elementals." Spell 1301090: melee attack power versus a
///   creature type (102, mask 8) of 36. The December 10 Forever tooltip also grants +24 Attack
///   Power (1335843) against every target at four pieces.
/// - (5) "Reduces the cooldown of your Stormstrike ability by 0.5 sec." Spell 1301709: a cooldown
///   mod (107, misc 11) of -500 ms on mask [0, 16] of family 11, which is Stormstrike (17364, an
///   8 sec cooldown).
///
/// The Spiritcaller's Storm:
///
/// - (2) "Improves your chance to hit by 1.0%." Spell 1300959: a melee and a spell hit aura of 1.
/// - (3) "Reduces the cooldown of your Earthbind Totem spell by 2 sec." Spell 1301053: a cooldown
///   mod (107, misc 11) of -2000 ms on Earthbind Totem (2484). Applied with no effect: nothing
///   registers Earthbind Totem (a slow, which no rotation casts).
/// - (4) "Increases damage done by your spells and effects by up to 21 when fighting Elementals."
///   Spell 1301092: spell damage versus a creature type (59, mask 8) of 21. The December 10 Forever tooltip also
///   grants 14 spell damage and healing (1335846) against every target at four pieces.
/// - (5) "Reduces the cooldown of your Lightning Mastery spell by 30 sec." Spell 1301711 after
///   hotfix push 114670 (client 1.60.1.71139, the Wowhead Forever tooltip of 5 December 2026;
///   before it the bonus took 1 sec off Lava Burst): a cooldown mod (107, misc 11) of -30000 ms
///   on mask [0, 16384] of family 11, which is Lightning Mastery (16166, the talent the notes of 2
///   November 2026 renamed from Elemental Mastery, a 3 min cooldown).
pub(crate) static CLIENT_ITEM_SETS: &[ClientItemSet] = &[
    ClientItemSet {
        set: ItemSet {
            id: 2110,
            name: "The Spiritcaller's Rage",
            alternative_name: "",
            bonuses: &[
                (2, spiritcallers_rage_2),
                (3, spiritcallers_rage_3),
                (4, spiritcallers_rage_4),
                (5, spiritcallers_rage_5),
            ],
            required_profession: "",
        },
        not_prepared: &[],
    },
    ClientItemSet {
        set: ItemSet {
            id: 2111,
            name: "The Spiritcaller's Storm",
            alternative_name: "",
            bonuses: &[
                (2, spiritcallers_storm_2),
                (3, spiritcallers_storm_3),
                (4, spiritcallers_storm_4),
                (5, spiritcallers_storm_5),
            ],
            required_profession: "",
        },
        not_prepared: &[],
    },
];

/// Tier 1 Enhancement: increases your attack speed and casting speed by 1%.
fn spiritcallers_rage_2(env: &mut Environment, aura: AuraId) {
    env.sim.attach_set_haste(aura);
    env.sim.expose_to_apl(aura, 1300957);
}

/// Tier 1 Enhancement: increases the radius of effect of your beneficial Air and Earth totems by
/// 10 yds. The engine models no totem radius, so the bonus is the status aura alone.
fn spiritcallers_rage_3(env: &mut Environment, aura: AuraId) {
    env.sim.expose_to_apl(aura, 1301051);
}

/// Tier 1 Enhancement: +36 Attack Power against Elementals.
fn spiritcallers_rage_4(env: &mut Environment, aura: AuraId) {
    env.sim.attach_stats_buff(
        aura,
        Stats::from_pairs(&[(Stat::AttackPower, 24.0), (Stat::RangedAttackPower, 24.0)]),
    );
    env.sim.attach_versus_attack_power(aura, ELEMENTAL, 36.0);
    env.sim.expose_to_apl(aura, 1301090);
}

/// Tier 1 Enhancement: reduces the cooldown of your Stormstrike ability by 0.5 sec.
fn spiritcallers_rage_5(env: &mut Environment, aura: AuraId) {
    let sim = &mut env.sim;
    sim.attach_spell_mod(
        aura,
        SpellModConfig {
            class_mask: masks::STORMSTRIKE_CAST,
            kind: SpellModType::CooldownFlat,
            time_value: -500 * MILLISECOND,
            ..SpellModConfig::default()
        },
    );
    sim.expose_to_apl(aura, 1301709);
}

/// Tier 1 Elemental: improves your chance to hit by 1.0%.
fn spiritcallers_storm_2(env: &mut Environment, aura: AuraId) {
    env.sim.attach_set_hit(aura);
    env.sim.expose_to_apl(aura, 1300959);
}

/// Tier 1 Elemental: reduces the cooldown of your Earthbind Totem spell by 2 sec. Earthbind Totem
/// is not a spell this engine registers, so the bonus is the status aura alone.
fn spiritcallers_storm_3(env: &mut Environment, aura: AuraId) {
    env.sim.expose_to_apl(aura, 1301053);
}

/// Tier 1 Elemental: increases damage done by your spells and effects by up to 21 when fighting
/// Elementals.
fn spiritcallers_storm_4(env: &mut Environment, aura: AuraId) {
    env.sim.attach_stats_buff(
        aura,
        Stats::from_pairs(&[(Stat::SpellDamage, 14.0), (Stat::HealingPower, 14.0)]),
    );
    env.sim.attach_versus_spell_damage(aura, ELEMENTAL, 21.0);
    env.sim.expose_to_apl(aura, 1301092);
}

/// Tier 1 Elemental: reduces the cooldown of your Lightning Mastery spell by 30 sec.
fn spiritcallers_storm_5(env: &mut Environment, aura: AuraId) {
    let sim = &mut env.sim;
    sim.attach_spell_mod(
        aura,
        SpellModConfig {
            class_mask: masks::ELEMENTAL_MASTERY,
            kind: SpellModType::CooldownFlat,
            time_value: -30 * SECOND,
            ..SpellModConfig::default()
        },
    );
    sim.expose_to_apl(aura, 1301711);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::contracts::request::Request;
    use crate::prepare::character::cooldown_type;
    use crate::prepare::env::Environment;
    use crate::prepare::sim::{NEVER_EXPIRES, SECOND};
    use crate::prepare::spell::school;

    const REQUEST: &str =
        include_str!("../../../../tests/classes/shaman/prepare/elemental.request.json");

    /// The stripped Elemental request wearing exactly these items.
    fn prepared_with(items: &[i32]) -> Environment {
        let mut value: serde_json::Value = serde_json::from_str(REQUEST).expect("a request");
        let items: Vec<_> = items.iter().map(|id| json!({ "id": id })).collect();
        value["raid"]["parties"][0]["players"][0]["equipment"] = json!({ "items": items });
        let bytes = serde_json::to_vec(&value).expect("json");
        let request = Request::from_json(&bytes).expect("parsed");
        Environment::new(request.message(), crate::classes::prepare_agent).expect("prepared")
    }

    /// Totem of the Storm (items.go): a permanent aura carrying the Lightning Bolt and Chain
    /// Lightning damage mod.
    #[test]
    fn totem_of_the_storm_registers_a_permanent_aura() {
        let env = prepared_with(&[23199]);
        let aura = env
            .sim
            .get_aura(env.player, "Increased Lightning Damage")
            .map(|id| env.sim.aura(id))
            .expect("the totem's aura");
        assert!(aura.active);
        assert_eq!(aura.duration, NEVER_EXPIRES);
    }

    /// Totem of Thunder (items.go): a permanent aura carrying the 1% Lightning Bolt crit mod.
    #[test]
    fn totem_of_thunder_registers_a_permanent_aura() {
        let env = prepared_with(&[228176]);
        let aura = env
            .sim
            .get_aura(env.player, "Totem of Thunder")
            .map(|id| env.sim.aura(id))
            .expect("the totem's aura");
        assert!(aura.active);
        assert_eq!(aura.duration, NEVER_EXPIRES);
    }

    /// Wushoolay's Charm of Spirits (items.go): Energized Shield for 20 seconds, and a use spell
    /// on a 3 minute cooldown that shares the burst trinket timer, a DPS cooldown.
    #[test]
    fn wushoolays_charm_registers_its_aura_and_use_spell() {
        let env = prepared_with(&[19956]);
        let sim = &env.sim;
        let aura = sim
            .get_aura(env.player, "Energized Shield")
            .map(|id| sim.aura(id))
            .expect("the charm's aura");
        assert_eq!(aura.duration, 20 * SECOND);
        let spell = sim
            .unit(env.player)
            .spellbook
            .iter()
            .map(|id| sim.spell(*id))
            .find(|spell| spell.action_id.item_id == 19956)
            .expect("the use spell");
        assert_eq!(spell.spell_school, school::NATURE);
        assert_eq!(spell.cd.duration, 180 * SECOND);
        assert_eq!(spell.shared_cd.duration, 20 * SECOND);
        let cooldowns = &sim.character(env.player).initial_major_cooldowns;
        assert!(cooldowns.iter().any(|mcd| {
            sim.spell(mcd.spell).action_id.item_id == 19956
                && mcd.cooldown_type == cooldown_type::DPS
        }));
    }

    /// The Five Thunders' 4 piece (item_sets.go) holds a 10 second Furious Storm aura.
    #[test]
    fn the_five_thunders_four_piece_registers_the_furious_storm() {
        let env = prepared_with(&[22095, 22096, 22097, 22098]);
        let aura = env
            .sim
            .get_aura(env.player, "The Furious Storm")
            .map(|id| env.sim.aura(id))
            .expect("the set's aura");
        assert_eq!(aura.duration, 10 * SECOND);
    }

    /// Gift of the Gathering Storm's 3 piece raises Chain Lightning's bounce multiplier by 5%,
    /// which the exporter reads after the reset.
    #[test]
    fn the_gathering_storm_set_raises_the_chain_lightning_bounce() {
        let bounce = |items: &[i32]| {
            let env = prepared_with(items);
            let effects = env.agent.export_effects(&env, &mut Vec::new());
            effects
                .iter()
                .find(|effect| effect["kind"] == "chain_lightning")
                .and_then(|effect| effect["bounce_bonus"].as_f64())
                .expect("the chain lightning effect")
        };
        assert_eq!(bounce(&[21398, 21399, 21400]), 0.05);
        assert_eq!(bounce(&[21398, 21399]), 0.0);
    }
}
