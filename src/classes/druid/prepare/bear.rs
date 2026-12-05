//! Go sim/druid's Feral Bear spells (barkskin.go, demoralizing_roar.go, enrage.go,
//! frenzied_regeneration.go, lacerate.go, primal_bite.go, maul.go, swipe.go).

use std::rc::Rc;

use crate::classes::druid::forms::{ANY, BEAR};
use crate::contracts::prepared_v2::ActionId;
use crate::prepare::aura_helpers::PseudoStatField;
use crate::prepare::buffs::generated::DEMORALIZING_ROAR;
use crate::prepare::character::constants::MAX_MELEE_RANGE;
use crate::prepare::character::{cooldown_type, MajorCooldown};
use crate::prepare::dbcenums::A_MOD_DAMAGE_PERCENT_TAKEN;
use crate::prepare::hotfix_113554;
use crate::prepare::levels::character_level;
use crate::prepare::major_cooldown::COOLDOWN_PRIORITY_DEFAULT;
use crate::prepare::sim::{AuraConfig, Cooldown, Duration, Rules, Sim, MILLISECOND};
use crate::prepare::spell::{
    school, Cast, CastConfig, CostOptions, DefenseType, DotConfig, ProcMask, SpellConfig, SpellFlag,
};
use crate::prepare::spelldata::{Ladder, Spell};
use crate::prepare::stats::{SchoolIndex, Stat};

use super::baseline::{aura_array_to_map, new_enemy_aura_array};
use super::{masks, Druid};

const DEMORALIZING_ROAR_RANKS: [i32; 5] = [99, 1735, 9490, 9747, 9898];
const LACERATE_RANKS: [i32; 3] = [414644, 1235826, 1235827];
/// The weapon hit every Lacerate rank triggers.
const LACERATE_HIT: i32 = 414647;
const PRIMAL_BITE_RANKS: [i32; 4] = [407995, 1238069, 1238070, 1238073];
const MAUL_RANKS: [i32; 7] = [6807, 6808, 6809, 8972, 9745, 9880, 9881];
const SWIPE_RANKS: [i32; 5] = [779, 780, 769, 9754, 9908];

/// The Primal Bite rank a level 60 druid casts: rank 4 (1238073) in the frozen data, rank 3
/// (1238070) under Forever's rules, where hotfix push 113531 removes rank 4 and gives rank 3 its
/// level and its 77 flat damage.
///
/// Below level 60 it is the rank the druid has trained, at the levels the live client teaches
/// them (40, 50 and 60; `hotfix_113554` patches ranks 1 and 2 to the client's rows): until 18 Nov
/// 2026 a levelling bear cast rank 3's 77 flat damage, and after the spellbook rule could not cast
/// it at all, rank 3 being one its spellbook leaves out.
pub(super) fn primal_bite_rank(rules: Rules) -> &'static Spell {
    match rules {
        Rules::Forever => {
            let ranks = [
                (hotfix_113554::row(rules, 407995), 40),
                (hotfix_113554::row(rules, 1238069), 50),
                (hotfix_113554::row(rules, 1238070), 60),
            ];
            crate::prepare::levels::known_rank_at(&ranks).unwrap_or(ranks[2].0)
        }
        Rules::GoReference => Ladder::ranked(&PRIMAL_BITE_RANKS).highest(),
    }
}

/// Lacerate's ranks under Forever's rules: push 113531 adds the talent's own rank (1328617,
/// level 25) and rank 2 (1328616, 34) below the frozen ladder (42, 50, 58), rows the store lacks
/// (`hotfix_113554`). A level 36 bear with the talent ticks 6 a stack; it could not cast Lacerate
/// before, the frozen ladder starting at 42.
pub(super) fn lacerate_rank(rules: Rules) -> &'static Spell {
    match rules {
        Rules::Forever => {
            let ranks = [
                (hotfix_113554::row(rules, 1_328_617), 25),
                (hotfix_113554::row(rules, 1_328_616), 34),
                (hotfix_113554::row(rules, LACERATE_RANKS[0]), 42),
                (hotfix_113554::row(rules, LACERATE_RANKS[1]), 50),
                (hotfix_113554::row(rules, LACERATE_RANKS[2]), 58),
            ];
            crate::prepare::levels::known_rank_at(&ranks).unwrap_or(ranks[4].0)
        }
        Rules::GoReference => Ladder::ranked(&LACERATE_RANKS).highest(),
    }
}

/// The bear's threat multipliers under the class tuning of 4 December 2026 (Blizzard's "Class
/// Tuning Incoming - December 4, 7"): Maul 1.2 (was 1.75), Lacerate's weapon hit 1.5 and its
/// bleed 2.3 (both 3.33), Primal Bite 2.1 (the post's "was 3"; the reference keeps Go's 1.5).
/// Threat is the server's and no client row states it; live hotfix push 114696 (5 December 2026)
/// carries the rest of the post's Druid lines and rewrites the Spell rows of every Maul, Lacerate
/// and Primal Bite rank with them.
pub(super) struct BearThreat {
    pub(super) maul: f64,
    pub(super) lacerate_hit: f64,
    pub(super) lacerate_bleed: f64,
    pub(super) primal_bite: f64,
}

pub(super) fn bear_threat(rules: Rules) -> BearThreat {
    match rules {
        Rules::Forever => BearThreat {
            maul: 1.2,
            lacerate_hit: 1.5,
            lacerate_bleed: 2.3,
            primal_bite: 2.1,
        },
        Rules::GoReference => BearThreat {
            maul: 1.75,
            lacerate_hit: 3.33,
            lacerate_bleed: 3.33,
            primal_bite: 1.5,
        },
    }
}

/// Swipe's share of attack power on each hit. The client rows state none for any rank. A Tauren
/// druid's combat log of levels 22 to 25 (client 1.60.1.70862, 7 November 2026) fits 0.0301 on
/// 457 rank 2 hits, 3% as rank 5's, and rank 1 takes the same; ranks 3 and 4 carry it,
/// unmeasured. The Go reference keeps its 5% literal on every rank.
pub(super) fn swipe_attack_power_share(rules: Rules) -> f64 {
    match rules {
        Rules::Forever => 0.03,
        Rules::GoReference => 0.05,
    }
}

/// Go `LacerateMaxStacks`.
pub(crate) const LACERATE_MAX_STACKS: i32 = 5;
/// maul.go's realism cooldown.
pub(crate) const MAUL_REALISM: Duration = 50 * MILLISECOND;

fn rage_cost(rank: &Spell, refund: f64) -> CostOptions {
    CostOptions {
        rage_cost: rank.cost() as i32,
        rage_refund: refund,
        ..CostOptions::default()
    }
}

fn gcd_cast(rank: &Spell) -> CastConfig {
    CastConfig {
        default_cast: Cast {
            gcd: rank.gcd(),
            ..Cast::default()
        },
        ignore_haste: true,
        ..CastConfig::default()
    }
}

impl Druid {
    /// Go `RegisterFeralTankSpells`.
    pub(super) fn register_feral_tank_spells(&mut self, sim: &mut Sim) {
        self.register_bear_form_spell(sim);
        self.register_barkskin(sim);
        self.register_demoralizing_roar_spell(sim);
        // Forever drops Faerie Fire (Feral); the Balance version is the only one.
        self.register_faerie_fire_spell(sim);
        self.register_enrage_spell(sim);
        self.register_frenzied_regeneration_spell(sim);
        self.register_lacerate_spell(sim);
        self.register_primal_bite_spell(sim);
        self.register_maul_spell(sim);
        self.register_swipe_bear_spell(sim);
    }

    /// Go `registerBarkskin`: 20% less Physical damage taken.
    fn register_barkskin(&mut self, sim: &mut Sim) {
        let unit = self.unit;
        let rank = Ladder::ranked(&[22812]).highest();
        let action = ActionId::spell(rank.id);
        let multiplier = 1.0 + rank.effect(A_MOD_DAMAGE_PERCENT_TAKEN, 1).base_value() / 100.0;

        let aura = sim.register_aura(
            unit,
            AuraConfig {
                label: "Barkskin".to_string(),
                action_id: Some(action.clone()),
                duration: rank.duration(),
                ..AuraConfig::default()
            },
        );
        sim.attach_multiplicative_pseudo_stat_buff(
            aura,
            PseudoStatField::SchoolDamageTakenMultiplier(SchoolIndex::Physical),
            multiplier,
        );

        // Grovekeeper Rage's 5 piece bonus takes 20 sec off the cooldown.
        let cooldown = super::items::barkskin_cooldown(
            sim,
            unit,
            rank.cooldown().max(rank.category_cooldown()),
        );
        let timer = sim.new_timer(unit);
        let spell = self.register_spell(
            sim,
            ANY,
            SpellConfig {
                action_id: action,
                spell_school: rank.spell_school(),
                defense_type: rank.defense_type_core(),
                flags: SpellFlag::APL,
                cast: CastConfig {
                    cd: Cooldown {
                        timer: Some(timer),
                        duration: cooldown,
                    },
                    default_cast: Cast {
                        gcd: rank.gcd(),
                        ..Cast::default()
                    },
                    ..CastConfig::default()
                },
                related_self_buff: Some(aura),
                ..SpellConfig::default()
            },
        );
        self.barkskin = Some(spell);
        sim.add_major_cooldown(
            unit,
            MajorCooldown {
                spell,
                priority: COOLDOWN_PRIORITY_DEFAULT,
                cooldown_type: cooldown_type::SURVIVAL,
                allow_spell_queueing: false,
                timings: Vec::new(),
            },
        );
    }

    /// Go `registerDemoralizingRoarSpell`.
    fn register_demoralizing_roar_spell(&mut self, sim: &mut Sim) {
        // registerDemoralizingRoarAura: Forever has no Feral Aggression node, so there are no
        // talent points to pass.
        let auras = new_enemy_aura_array(sim, |sim, target| {
            DEMORALIZING_ROAR.aura(sim, target, true, 0, 0.0)
        });
        self.demoralizing_roar_auras = auras.clone();

        let rank = Ladder::ranked(&DEMORALIZING_ROAR_RANKS).highest();
        let spell = self.register_spell(
            sim,
            BEAR,
            SpellConfig {
                action_id: ActionId::spell(rank.id),
                spell_school: rank.spell_school(),
                defense_type: rank.defense_type_core(),
                proc_mask: ProcMask::EMPTY,
                class_spell_mask: masks::DEMORALIZING_ROAR,
                flags: SpellFlag::APL,
                cost: rage_cost(rank, 0.0),
                cast: gcd_cast(rank),
                threat_multiplier: 1.0,
                // Two threat a level, the sim's long-standing value; the client states none.
                flat_threat_bonus: 2.0 * f64::from(character_level()),
                related_aura_arrays: aura_array_to_map(sim, &auras),
                ..SpellConfig::default()
            },
        );
        self.demoralizing_roar = Some(spell);
    }

    /// Go `registerEnrageSpell`: 2 Rage a second for 10 sec and an instant 10 Rage up front.
    fn register_enrage_spell(&mut self, sim: &mut Sim) {
        let unit = self.unit;
        let rank = Ladder::ranked(&[5229]).highest();
        let action = ActionId::spell(rank.id);

        const ARMOR_MULTIPLIER: f64 = 1.0 - 0.27;
        let aura = sim.register_aura(
            unit,
            AuraConfig {
                label: "Enrage".to_string(),
                action_id: Some(action.clone()),
                duration: rank.duration(),
                on_gain: Some(Rc::new(move |sim: &mut Sim, _| {
                    sim.apply_dynamic_equip_scaling(unit, Stat::Armor, ARMOR_MULTIPLIER);
                })),
                on_expire: Some(Rc::new(move |sim: &mut Sim, _| {
                    sim.apply_dynamic_equip_scaling(unit, Stat::Armor, 1.0 / ARMOR_MULTIPLIER);
                })),
                ..AuraConfig::default()
            },
        );
        self.st.enrage_aura.set(Some(aura));

        let timer = sim.new_timer(unit);
        let spell = self.register_spell(
            sim,
            BEAR,
            SpellConfig {
                action_id: action,
                class_spell_mask: masks::ENRAGE,
                flags: SpellFlag::APL,
                cast: CastConfig {
                    cd: Cooldown {
                        timer: Some(timer),
                        duration: rank.cooldown().max(rank.category_cooldown()),
                    },
                    ignore_haste: true,
                    ..CastConfig::default()
                },
                related_self_buff: Some(aura),
                ..SpellConfig::default()
            },
        );
        self.enrage = Some(spell);
        sim.add_major_cooldown(
            unit,
            MajorCooldown {
                spell,
                priority: COOLDOWN_PRIORITY_DEFAULT,
                cooldown_type: cooldown_type::DPS,
                allow_spell_queueing: false,
                timings: Vec::new(),
            },
        );
    }

    /// Go `registerFrenziedRegenerationSpell`.
    fn register_frenzied_regeneration_spell(&mut self, sim: &mut Sim) {
        let unit = self.unit;
        let rank = Ladder::ranked(&[22842]).highest();
        let action = ActionId::spell(rank.id);

        let aura = sim.register_aura(
            unit,
            AuraConfig {
                label: "Frenzied Regeneration".to_string(),
                action_id: Some(action.clone()),
                duration: rank.duration(),
                ..AuraConfig::default()
            },
        );
        self.st.frenzied_regeneration_aura.set(Some(aura));

        let timer = sim.new_timer(unit);
        let spell = self.register_spell(
            sim,
            BEAR,
            SpellConfig {
                action_id: action,
                spell_school: rank.spell_school(),
                proc_mask: ProcMask::EMPTY,
                class_spell_mask: masks::FRENZIED_REGENERATION,
                flags: SpellFlag::APL | SpellFlag::HELPFUL,
                cast: CastConfig {
                    default_cast: Cast {
                        gcd: rank.gcd(),
                        ..Cast::default()
                    },
                    cd: Cooldown {
                        timer: Some(timer),
                        duration: rank.cooldown().max(rank.category_cooldown()),
                    },
                    ignore_haste: true,
                    ..CastConfig::default()
                },
                related_self_buff: Some(aura),
                ..SpellConfig::default()
            },
        );
        self.frenzied_regeneration = Some(spell);
        sim.add_major_cooldown(
            unit,
            MajorCooldown {
                spell,
                priority: COOLDOWN_PRIORITY_DEFAULT,
                cooldown_type: cooldown_type::SURVIVAL,
                allow_spell_queueing: false,
                timings: Vec::new(),
            },
        );
    }

    /// Go `registerLacerateSpell`. Hotfix push 113531 makes Lacerate a talent (1328617), so under
    /// Forever's rules a druid without it has no Lacerate. Its two new low ranks leave the level
    /// 60 rank 1235827 as it was.
    fn register_lacerate_spell(&mut self, sim: &mut Sim) {
        if sim.rules == Rules::Forever && !self.tal.lacerate {
            return;
        }
        let rank = lacerate_rank(sim.rules);
        let tick = rank.periodic_effect();
        let spell = self.register_spell(
            sim,
            BEAR,
            SpellConfig {
                action_id: ActionId::spell(rank.id),
                spell_school: rank.spell_school(),
                defense_type: rank.defense_type_core(),
                proc_mask: ProcMask::MELEE_MH_SPECIAL,
                class_spell_mask: masks::LACERATE,
                flags: SpellFlag::MELEE_METRICS | SpellFlag::APL,
                rank: rank.rank_number(),
                cost: rage_cost(rank, rank.miss_refund()),
                cast: gcd_cast(rank),
                damage_multiplier: 1.0,
                threat_multiplier: bear_threat(sim.rules).lacerate_bleed,
                max_range: MAX_MELEE_RANGE,
                dot: DotConfig {
                    aura: AuraConfig {
                        label: "Lacerate".to_string(),
                        max_stacks: LACERATE_MAX_STACKS,
                        duration: rank.duration(),
                        ..AuraConfig::default()
                    },
                    number_of_ticks: (rank.duration() / tick.period()) as i32,
                    tick_length: tick.period(),
                    ..DotConfig::default()
                },
                ..SpellConfig::default()
            },
        );
        self.lacerate = Some(spell);
        if sim.rules == Rules::Forever {
            self.register_lacerate_hit_spell(sim, rank);
        }
    }

    /// The weapon hit every Lacerate rank casts by script (414647). Since client 71037 its class
    /// flags (word 3, 0x8) sit inside Natural Instinct's mask (word 3 went 0 to 0x88), so its
    /// crits take the talent's bonus like the bleed's; on client 70862 they dealt x2.0 (147 crits
    /// in a level 37 to 41 bear's log), and Blizzard's notes of 9 November name Natural Instinct
    /// not applying to Lacerate as a fixed bug. Its row's No Active Defense
    /// keeps block off it: 0 of 790 hits were blocked. The cast is what misses, is dodged or
    /// parried: every miss in the log names the rank.
    fn register_lacerate_hit_spell(&mut self, sim: &mut Sim, rank: &'static Spell) {
        let spell = self.register_spell(
            sim,
            BEAR,
            SpellConfig {
                action_id: ActionId::spell(LACERATE_HIT),
                spell_school: rank.spell_school(),
                defense_type: rank.defense_type_core(),
                proc_mask: ProcMask::MELEE_MH_SPECIAL,
                class_spell_mask: masks::LACERATE_HIT,
                flags: SpellFlag::MELEE_METRICS,
                rank: rank.rank_number(),
                damage_multiplier: 1.0,
                threat_multiplier: bear_threat(sim.rules).lacerate_hit,
                max_range: MAX_MELEE_RANGE,
                ..SpellConfig::default()
            },
        );
        self.lacerate_hit = Some(spell);
    }

    /// Go `registerPrimalBiteSpell`.
    fn register_primal_bite_spell(&mut self, sim: &mut Sim) {
        if !self.tal.primal_bite {
            return;
        }
        let unit = self.unit;
        let rank = primal_bite_rank(sim.rules);
        let timer = sim.new_timer(unit);
        let mut cast = gcd_cast(rank);
        cast.cd = Cooldown {
            timer: Some(timer),
            duration: rank.cooldown().max(rank.category_cooldown()),
        };
        let spell = self.register_spell(
            sim,
            BEAR,
            SpellConfig {
                action_id: ActionId::spell(rank.id),
                spell_school: rank.spell_school(),
                defense_type: rank.defense_type_core(),
                proc_mask: ProcMask::MELEE_MH_SPECIAL,
                class_spell_mask: masks::PRIMAL_BITE,
                flags: SpellFlag::MELEE_METRICS | SpellFlag::APL,
                rank: rank.rank_number(),
                cost: rage_cost(rank, rank.miss_refund()),
                cast,
                damage_multiplier: 1.0,
                threat_multiplier: bear_threat(sim.rules).primal_bite,
                max_range: MAX_MELEE_RANGE,
                ..SpellConfig::default()
            },
        );
        self.primal_bite = Some(spell);
    }

    /// Go `registerMaulSpell`: the strike that fires on the next swing and the queue spell and
    /// aura a rotation presses.
    fn register_maul_spell(&mut self, sim: &mut Sim) {
        let unit = self.unit;
        let rank = Ladder::ranked(&MAUL_RANKS).highest();
        let strike = self.register_spell(
            sim,
            BEAR,
            SpellConfig {
                action_id: ActionId::spell(rank.id),
                spell_school: rank.spell_school(),
                defense_type: rank.defense_type_core(),
                proc_mask: ProcMask::MELEE_MH_SPECIAL,
                class_spell_mask: masks::MAUL,
                flags: SpellFlag::MELEE_METRICS,
                rank: rank.rank_number(),
                cost: rage_cost(rank, rank.miss_refund()),
                cast: CastConfig {
                    default_cast: Cast {
                        non_empty: true,
                        ..Cast::default()
                    },
                    ..CastConfig::default()
                },
                damage_multiplier: 1.0,
                threat_multiplier: bear_threat(sim.rules).maul,
                max_range: MAX_MELEE_RANGE,
                ..SpellConfig::default()
            },
        );
        // The strike is held in a local variable in Go, not a Druid field: the exporter lists no
        // form for it.
        self.form_masks.retain(|(spell, _)| *spell != strike);
        self.maul_strike = Some(strike);

        // makeMaulQueueSpellAndAura.
        let queue_action = super::with_tag(rank.id, 1);
        let aura = sim.register_aura(
            unit,
            AuraConfig {
                label: "Maul Queue Aura".to_string(),
                action_id: Some(queue_action.clone()),
                duration: crate::prepare::sim::NEVER_EXPIRES,
                on_reset: Some(Rc::new(|_: &mut Sim, _| {})),
                on_gain: Some(Rc::new(|_: &mut Sim, _| {})),
                on_expire: Some(Rc::new(|_: &mut Sim, _| {})),
                ..AuraConfig::default()
            },
        );
        self.st.maul_queue_aura.set(Some(aura));
        // druid.maulRealismICD: a cooldown with a timer of its own.
        sim.new_timer(unit);

        let queue = self.register_spell(
            sim,
            BEAR,
            SpellConfig {
                action_id: queue_action,
                spell_school: school::PHYSICAL,
                defense_type: DefenseType::Melee,
                proc_mask: ProcMask::MELEE_MH_SPECIAL,
                flags: SpellFlag::MELEE_METRICS | SpellFlag::APL | SpellFlag::NO_METRICS,
                cast: CastConfig {
                    default_cast: Cast {
                        non_empty: true,
                        ..Cast::default()
                    },
                    ..CastConfig::default()
                },
                ..SpellConfig::default()
            },
        );
        self.maul = Some(queue);
    }

    /// Go `registerSwipeBearSpell`.
    fn register_swipe_bear_spell(&mut self, sim: &mut Sim) {
        let rank = Ladder::ranked(&SWIPE_RANKS).highest();
        let spell = self.register_spell(
            sim,
            BEAR,
            SpellConfig {
                action_id: ActionId::spell(rank.id),
                spell_school: rank.spell_school(),
                defense_type: rank.defense_type_core(),
                proc_mask: ProcMask::MELEE_MH_SPECIAL,
                class_spell_mask: masks::SWIPE,
                flags: SpellFlag::MELEE_METRICS | SpellFlag::APL,
                cost: rage_cost(rank, rank.miss_refund()),
                cast: gcd_cast(rank),
                damage_multiplier: 1.0,
                // Season of Discovery's "Modifies Threat +101%", which the client does not carry.
                threat_multiplier: 2.0,
                max_range: MAX_MELEE_RANGE,
                ..SpellConfig::default()
            },
        );
        self.swipe = Some(spell);
    }
}
