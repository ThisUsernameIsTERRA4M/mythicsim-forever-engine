//! Go sim/druid's Feral Cat spells (claw.go, shred.go, ravage.go, rake.go, rip.go,
//! ferocious_bite.go, prowl.go, shifting_power.go) and talents_feral_combat.go.

use std::rc::Rc;

use crate::classes::druid::forms::{ANY, BEAR, CAT};
use crate::contracts::prepared_v2::ActionId;
use crate::prepare::aura_helpers::{CallbackMask, HitOutcome, ProcTrigger};
use crate::prepare::character::constants::MAX_MELEE_RANGE;
use crate::prepare::character::{cooldown_type, MajorCooldown};
use crate::prepare::dbcenums::{
    A_ADD_FLAT_MODIFIER, A_ADD_PCT_MODIFIER, A_MOD_DECREASE_SPEED, A_MOD_DODGE_PERCENT,
    SPELLMOD_COOLDOWN, SPELLMOD_CRIT_DAMAGE_BONUS, SPELLMOD_DAMAGE,
};
use crate::prepare::hotfix_113554;
use crate::prepare::levels::character_level;
use crate::prepare::major_cooldown::COOLDOWN_PRIORITY_DEFAULT;
use crate::prepare::sim::{
    AuraConfig, Cooldown, EventCallbacks, Rules, Sim, MILLISECOND, NEVER_EXPIRES, SECOND,
};
use crate::prepare::spell::{
    school, Cast, CastConfig, CostOptions, DotConfig, ProcMask, SpellConfig, SpellFlag,
};
use crate::prepare::spell_mod::{SpellModConfig, SpellModType};
use crate::prepare::spelldata::{Ladder, Spell};
use crate::prepare::stats::{Stat, Stats};

use super::{masks, Druid};

const CLAW_RANKS: [i32; 5] = [1082, 3029, 5201, 9849, 9850];
const SHRED_RANKS: [i32; 5] = [5221, 6800, 8992, 9829, 9830];
const RAVAGE_RANKS: [i32; 4] = [6785, 6787, 9866, 9867];
const RAKE_RANKS: [i32; 4] = [1822, 1823, 1824, 9904];
const RIP_RANKS: [i32; 6] = [1079, 9492, 9493, 9752, 9894, 9896];
const BITE_RANKS: [i32; 5] = [22568, 22827, 22828, 22829, 31018];
const PROWL_RANKS: [i32; 3] = [5215, 6783, 9913];

/// Poised's aura, the row of hotfix push 113578 that holds the discount: one charge of -10 Energy
/// on Claw, Rake, Shred, Ravage, Pounce, Rip, Ferocious Bite and Cower. The passive that grants
/// it, learned at level 32 ("While at maximum Energy, and out of combat"), is 1328829. Both are
/// in Wowhead's Forever data and wowsims/forever #836; they replace the provisional id 1399003
/// the notes of 2 November 2026 needed before the client had a row.
pub(crate) const POISED_SPELL_ID: i32 = 1_328_827;
/// The Energy Poised takes off the next Energy ability.
pub(crate) const POISED_COST_REDUCTION: i32 = 10;

/// The weapon damage percent of Shred, Claw and Ravage under these rules. Blizzard's development
/// notes of 2 November 2026 set them to 200%, 140% and 435% (the rows state 155%, 110% and
/// 350%, which the Go reference keeps); wowsims/forever #823 takes the same numbers.
fn weapon_multiplier(rules: Rules, ladder: &Ladder, forever: f64) -> f64 {
    match rules {
        Rules::Forever => forever,
        Rules::GoReference => ladder
            .effect_at(2)
            .fraction_at(ladder.highest().rank_number()),
    }
}

/// The notes of 2 November 2026 raise Rip's, Rake's and Ferocious Bite's base damage and attack
/// power scaling by "about 25%". The live rows state the new base damage (`hotfix_113554`); no
/// row or tooltip states the attack power shares, which are server side literals, so each is
/// measured in game: Rip's and Rake's on 7 November 2026 (below), Ferocious Bite's on client
/// 1.60.1.70862, 0.037 a combo point. Rank 1 fits 0.03683 to 0.03707 over 157 landed bites and
/// ranks 2 and 3 read 0.0367 to 0.0376 over 24; ranks 4 to 6 carry the share, unmeasured (the
/// notes' 25% would give 0.0375). 0.03 for the Go reference.
pub(super) fn ferocious_bite_attack_power_share(rules: Rules) -> f64 {
    match rules {
        Rules::Forever => 0.037,
        Rules::GoReference => 0.03,
    }
}

/// Rake's share of attack power, on the hit and on every tick. A Tauren druid's combat log of
/// levels 22 to 25 (client 1.60.1.70862, 7 November 2026) fits 0.0648 on the hit and 0.0652 on
/// the tick: at 221 attack power with Savage Fury 2/2 the hit read 45 on 26 of 26 hits and the
/// tick 37 on 55 of 55, where 0.06875 gives a tick of 38. A weapon damage buff moved neither, so
/// neither has a weapon term. Measured on rank 1; ranks 2 to 4 carry its share, unmeasured. The
/// Go reference keeps its 5% literal.
pub(super) fn rake_attack_power_share(rules: Rules) -> f64 {
    match rules {
        Rules::Forever => 0.065,
        Rules::GoReference => 0.05,
    }
}

/// Rip's share of attack power a tick for each combo point (up to four), read at each tick, not
/// snapshotted. The same log read 17 ticks at 3 and 4 combo points and 192 to 239 attack power,
/// which fit floor(4 + 5.5 x points + k x attack power x points) for k from 0.0113 to 0.0115.
/// Measured on rank 1; ranks 2 to 6 carry its share, unmeasured. The Go reference keeps its 1%.
pub(super) fn rip_attack_power_share_per_combo_point(rules: Rules) -> f64 {
    match rules {
        Rules::Forever => 0.0114,
        Rules::GoReference => 0.01,
    }
}

/// The row of the highest rank of a cat spell the character knows under `rules`: the live row
/// under Forever's rules. At level 60 that is the top rank; a levelling cat knows the rank its
/// spellbook or level gives it. Taken as the top rank at every level, a level 58 cat's Rip (rank
/// 6, level 60) and a level 30 cat's Rake (rank 4, level 54) were unlearned and never cast.
pub(super) fn cat_rank(rules: Rules, ranks: &[i32]) -> &'static Spell {
    hotfix_113554::row(rules, Ladder::ranked(ranks).highest_for(rules).id)
}

/// Rend and Tear's damage multiplier at a rank: 2% a rank in the client rows, 3% a rank under
/// the development notes of 2 November 2026 (Forever's rules). Wowhead's Forever tooltip of the
/// talent spell reads "by 20%" on 4 November, which is the row's own base points (20 in the frozen
/// data as well, next to a per rank curve of 2 to 10), not a rank value: Genesis, Naturalist and
/// Predatory Strikes read their row bases the same way, so it is not taken as 4% a rank.
pub(super) fn rend_and_tear_multiplier(rules: Rules, rank: i32) -> f64 {
    match rules {
        Rules::Forever => 1.0 + 0.03 * f64::from(rank),
        Rules::GoReference => Ladder::talent(1223246, 5).effect_at(1).multiplier_at(rank),
    }
}

fn energy_cost(rank: &Spell) -> CostOptions {
    CostOptions {
        energy_cost: rank.cost() as i32,
        energy_refund: rank.miss_refund(),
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

/// The base of a melee special's `SpellConfig`: school, defense, proc mask, flags and rank.
fn melee_special(rank: &Spell, mask: i64, extra_flags: SpellFlag) -> SpellConfig {
    SpellConfig {
        action_id: ActionId::spell(rank.id),
        spell_school: rank.spell_school(),
        defense_type: rank.defense_type_core(),
        proc_mask: ProcMask::MELEE_MH_SPECIAL,
        class_spell_mask: mask,
        flags: SpellFlag::MELEE_METRICS | SpellFlag::APL | extra_flags,
        rank: rank.rank_number(),
        cost: energy_cost(rank),
        cast: gcd_cast(rank),
        threat_multiplier: 1.0,
        max_range: MAX_MELEE_RANGE,
        ..SpellConfig::default()
    }
}

impl Druid {
    /// Go `RegisterFeralCatSpells`.
    pub(super) fn register_feral_cat_spells(&mut self, sim: &mut Sim) {
        self.register_cat_form_spell(sim);

        // Forever has no Cat-form Mangle.
        self.register_rake_spell(sim);
        self.register_rip_spell(sim);
        self.register_ferocious_bite_spell(sim);
        // Forever drops Faerie Fire (Feral); the Balance version is the only one.
        self.register_faerie_fire_spell(sim);
        self.register_shred_spell(sim);
        self.register_claw_spell(sim);
        self.register_prowl_spell(sim);
        self.register_poised_aura(sim);
        self.register_ravage_spell(sim);
        self.register_shifting_power_spell(sim);
        // A cat that leaves its form to refresh Moonfire.
        self.register_moonfire_spell(sim);
    }

    fn register_claw_spell(&mut self, sim: &mut Sim) {
        let ladder = Ladder::ranked(&CLAW_RANKS);
        let rank = ladder.highest();
        let weapon_multiplier = weapon_multiplier(sim.rules, &ladder, 1.40);
        let mut config = melee_special(rank, masks::CLAW, SpellFlag::NONE);
        config.damage_multiplier = weapon_multiplier;
        self.claw = Some(self.register_spell(sim, CAT, config));
    }

    fn register_shred_spell(&mut self, sim: &mut Sim) {
        let ladder = Ladder::ranked(&SHRED_RANKS);
        let rank = ladder.highest();
        let weapon_multiplier = weapon_multiplier(sim.rules, &ladder, 2.00);
        let mut config = melee_special(rank, masks::SHRED, SpellFlag::NONE);
        config.damage_multiplier = weapon_multiplier;
        self.shred = Some(self.register_spell(sim, CAT, config));
    }

    fn register_ravage_spell(&mut self, sim: &mut Sim) {
        let ladder = Ladder::ranked(&RAVAGE_RANKS);
        let rank = ladder.highest();
        let weapon_multiplier = weapon_multiplier(sim.rules, &ladder, 4.35);
        let mut config = melee_special(rank, masks::RAVAGE, SpellFlag::CANNOT_BE_DODGED);
        config.damage_multiplier = weapon_multiplier;
        self.ravage = Some(self.register_spell(sim, CAT, config));
    }

    fn register_rake_spell(&mut self, sim: &mut Sim) {
        let rank = cat_rank(sim.rules, &RAKE_RANKS);
        let tick = rank.periodic_effect();
        let mut config = melee_special(rank, masks::RAKE, SpellFlag::IGNORE_RESISTS);
        config.damage_multiplier = 1.0;
        config.dot = DotConfig {
            aura: AuraConfig {
                label: "Rake".to_string(),
                duration: rank.duration(),
                ..AuraConfig::default()
            },
            number_of_ticks: (rank.duration() / tick.period()) as i32,
            tick_length: tick.period(),
            ..DotConfig::default()
        };
        self.rake = Some(self.register_spell(sim, CAT, config));
    }

    fn register_rip_spell(&mut self, sim: &mut Sim) {
        let rank = cat_rank(sim.rules, &RIP_RANKS);
        let tick = rank.periodic_effect();
        let mut config = melee_special(rank, masks::RIP, SpellFlag::NONE);
        config.damage_multiplier = 1.0;
        config.dot = DotConfig {
            aura: AuraConfig {
                label: "Rip".to_string(),
                ..AuraConfig::default()
            },
            number_of_ticks: (rank.duration() / tick.period()) as i32,
            tick_length: tick.period(),
            ..DotConfig::default()
        };
        self.rip = Some(self.register_spell(sim, CAT, config));
    }

    fn register_ferocious_bite_spell(&mut self, sim: &mut Sim) {
        let rank = cat_rank(sim.rules, &BITE_RANKS);
        let mut config = melee_special(rank, masks::FEROCIOUS_BITE, SpellFlag::NONE);
        config.damage_multiplier = 1.0;
        self.ferocious_bite = Some(self.register_spell(sim, CAT, config));
    }

    /// Poised (notes of 2 November 2026, Forever's rules only): learned at level 32. Out of combat
    /// at maximum Energy the druid in Cat Form gains Poised, which takes 10 Energy off the next
    /// Energy ability. Only the opener sees it, so the fight activates it at its start in Cat
    /// Form and the first Energy ability spends it, as the Rogue's does.
    fn register_poised_aura(&mut self, sim: &mut Sim) {
        if sim.rules != Rules::Forever {
            return;
        }
        let unit = self.unit;
        let cost_mod = sim.add_dynamic_mod(
            unit,
            SpellModConfig {
                kind: SpellModType::PowerCostFlat,
                class_mask: masks::ENERGY_ABILITIES,
                int_value: -POISED_COST_REDUCTION,
                ..SpellModConfig::default()
            },
        );
        let aura = sim.register_aura(
            unit,
            AuraConfig {
                label: "Poised".to_string(),
                action_id: Some(ActionId::spell(POISED_SPELL_ID)),
                duration: NEVER_EXPIRES,
                on_gain: Some(Rc::new(move |sim: &mut Sim, _| {
                    sim.activate_spell_mod(cost_mod);
                })),
                on_expire: Some(Rc::new(move |sim: &mut Sim, _| {
                    sim.deactivate_spell_mod(cost_mod);
                })),
                events: EventCallbacks {
                    on_apply_effects: true,
                    ..EventCallbacks::default()
                },
                ..AuraConfig::default()
            },
        );
        self.poised_aura = Some(aura);
    }

    fn register_prowl_spell(&mut self, sim: &mut Sim) {
        let unit = self.unit;
        let rank = Ladder::ranked(&PROWL_RANKS).highest();
        let action = ActionId::spell(rank.id);
        let movement_speed_multiplier =
            1.0 + rank.effect(A_MOD_DECREASE_SPEED, 0).base_value() / 100.0;

        let icd = Cooldown {
            timer: Some(sim.new_timer(unit)),
            duration: rank.cooldown().max(rank.category_cooldown()),
        };

        let aura = sim.register_aura(
            unit,
            AuraConfig {
                label: "Prowl".to_string(),
                action_id: Some(action.clone()),
                duration: NEVER_EXPIRES,
                on_gain: Some(Rc::new(move |sim: &mut Sim, _| {
                    sim.multiply_movement_speed(unit, movement_speed_multiplier);
                    // No white swing goes out from Prowl: the swing replacement keeps the swing.
                    sim.unit_mut(unit).auto_attacks.replace_mh_swing = true;
                })),
                events: EventCallbacks {
                    on_spell_hit_dealt: true,
                    ..EventCallbacks::default()
                },
                on_expire: Some(Rc::new(move |sim: &mut Sim, _| {
                    sim.multiply_movement_speed(unit, 1.0 / movement_speed_multiplier);
                    sim.unit_mut(unit).auto_attacks.replace_mh_swing = false;
                })),
                ..AuraConfig::default()
            },
        );
        self.prowl_aura = Some(aura);

        if let Some(cat_aura) = self.cat_form_aura {
            sim.apply_on_expire(
                cat_aura,
                Rc::new(move |sim: &mut Sim, _| {
                    if sim.aura(aura).active {
                        sim.deactivate(aura);
                    }
                }),
            );
        }

        let spell = self.register_spell(
            sim,
            ANY,
            SpellConfig {
                action_id: action,
                spell_school: rank.spell_school(),
                proc_mask: ProcMask::EMPTY,
                flags: SpellFlag::APL,
                cast: CastConfig {
                    cd: icd,
                    ..CastConfig::default()
                },
                ..SpellConfig::default()
            },
        );
        self.prowl = Some(spell);
    }

    /// Go `registerShiftingPowerSpell`.
    fn register_shifting_power_spell(&mut self, sim: &mut Sim) {
        if !self.tal.shifting_power {
            return;
        }
        let unit = self.unit;
        // Hotfix push 113531 halves the cooldown to 8 sec under Forever's rules.
        let rank = hotfix_113554::row(sim.rules, 1322605);
        let mana = rank.mana_cost();
        let timer = sim.new_timer(unit);
        let spell = self.register_spell(
            sim,
            CAT,
            SpellConfig {
                action_id: ActionId::spell(rank.id),
                class_spell_mask: masks::SHIFTING_POWER,
                flags: SpellFlag::NO_ON_CAST_COMPLETE | SpellFlag::APL,
                cost: CostOptions {
                    mana_base_cost_percent: mana.base_cost_percent,
                    mana_flat_cost: mana.flat_cost,
                    ..CostOptions::default()
                },
                cast: CastConfig {
                    default_cast: Cast {
                        gcd: rank.gcd(),
                        ..Cast::default()
                    },
                    ignore_haste: true,
                    cd: Cooldown {
                        timer: Some(timer),
                        duration: rank.cooldown().max(rank.category_cooldown()),
                    },
                    ..CastConfig::default()
                },
                ..SpellConfig::default()
            },
        );
        self.shifting_power = Some(spell);
    }

    /// Go `registerFeralCombatTalents`.
    pub(super) fn register_feral_combat_talents(&mut self, sim: &mut Sim) {
        // Tier 1
        self.apply_ferocity(sim);
        self.apply_heart_of_the_wild(sim);

        // Tier 2
        self.apply_feral_swiftness(sim);
        self.apply_feral_instincts(sim);
        // Brutal Impact is not modelled.
        self.apply_thick_hide(sim);

        // Tier 3
        self.apply_shredding_attacks(sim);
        self.apply_savage_fury(sim);
        // Feral Charge is not modelled; Sharpened Claws is applied in forms.

        // Tier 4: Shifting Power and Primal Bite are spells; Predatory Strikes is in forms.
        self.apply_blood_frenzy(sim);

        // Tier 5
        self.apply_improved_shifting_power(sim);
        self.apply_natural_instinct(sim);

        // Tier 6
        self.apply_natural_reaction(sim);
        self.apply_rend_and_tear(sim);

        // Tier 7
        self.apply_berserk(sim);
    }

    /// Forever swaps the armor multiplier for flat base Armor from level and defense skill, and
    /// the form's own armor multiplier applies on top of it.
    fn apply_thick_hide(&mut self, sim: &mut Sim) {
        if self.tal.thick_hide == 0 {
            return;
        }
        let unit = self.unit;
        let ladder = Ladder::talent(16929, 3);
        let per_defense = ladder.effect_at(1).fraction_at(self.tal.thick_hide);
        let per_level = ladder.effect_at(2).value_at(self.tal.thick_hide);

        // Defense skill is the rating the gear carries divided by the rating a point costs.
        let defense_skill = sim.equip_stats(unit)[Stat::DefenseRating]
            / crate::prepare::character::constants::DEFENSE_RATING_PER_DEFENSE_LEVEL;
        // talents_feral_combat.go 60 is one fused multiply-add: the level product is rounded
        // and the defense product is added exactly.
        let mut armor =
            per_defense.mul_add(defense_skill, per_level * f64::from(character_level()));
        if self.st.starting_form & BEAR != 0 {
            armor *= super::forms::known_bear_form().armor_multiplier;
        }
        sim.add_stat(unit, Stat::Armor, armor);
    }

    /// Natural Instinct: extra critical strike damage on every ability the druid uses.
    fn apply_natural_instinct(&mut self, sim: &mut Sim) {
        if self.tal.natural_instinct == 0 {
            return;
        }
        sim.add_static_mod(
            self.unit,
            SpellModConfig {
                // Lacerate's weapon hit is registered only under Forever's rules.
                class_mask: masks::ALL | masks::LACERATE_HIT,
                school: school::PHYSICAL,
                kind: SpellModType::CritMultiplierFlat,
                float_value: Ladder::talent(1223242, 2)
                    .effect(A_ADD_PCT_MODIFIER, SPELLMOD_CRIT_DAMAGE_BONUS)
                    .fraction_at(self.tal.natural_instinct),
                ..SpellModConfig::default()
            },
        );
    }

    /// +2% Intellect a rank in every form. The Cat and Bear form bonuses are applied
    /// dynamically in the form auras.
    fn apply_heart_of_the_wild(&mut self, sim: &mut Sim) {
        if self.tal.heart_of_the_wild == 0 {
            return;
        }
        let multiplier = Ladder::talent(17003, 5)
            .effect(crate::prepare::dbcenums::A_MOD_TOTAL_STAT_PERCENTAGE, 0)
            .multiplier_at(self.tal.heart_of_the_wild);
        sim.unit_mut(self.unit)
            .sdm
            .multiply_stat(Stat::Intellect, multiplier);
    }

    fn apply_feral_swiftness(&mut self, sim: &mut Sim) {
        if self.tal.feral_swiftness == 0 {
            return;
        }
        let mut bonus = Stats::default();
        bonus[Stat::DodgeRating] =
            crate::prepare::character::constants::DODGE_RATING_PER_DODGE_PERCENT
                * Ladder::talent(17002, 2)
                    .effect(A_MOD_DODGE_PERCENT, 0)
                    .value_at(self.tal.feral_swiftness);
        if let Some(aura) = self.cat_form_aura {
            sim.attach_stats_buff(aura, bonus);
        }
        if let Some(aura) = self.bear_form_aura {
            sim.attach_stats_buff(aura, bonus);
        }
    }

    /// Ferocity: one less Energy or Rage a rank on the feral builders.
    fn apply_ferocity(&mut self, sim: &mut Sim) {
        if self.tal.ferocity == 0 {
            return;
        }
        sim.add_static_mod(
            self.unit,
            SpellModConfig {
                class_mask: masks::CLAW
                    | masks::RAKE
                    | masks::PRIMAL_BITE
                    | masks::MAUL
                    | masks::SWIPE,
                kind: SpellModType::PowerCostFlat,
                int_value: -self.tal.ferocity,
                ..SpellModConfig::default()
            },
        );
    }

    /// Forever's Savage Fury names Shred, which Classic's did not.
    fn apply_savage_fury(&mut self, sim: &mut Sim) {
        if self.tal.savage_fury == 0 {
            return;
        }
        sim.add_static_mod(
            self.unit,
            SpellModConfig {
                class_mask: masks::CLAW | masks::RAKE | masks::SHRED | masks::MAUL | masks::SWIPE,
                kind: SpellModType::DamageDoneFlat,
                float_value: Ladder::talent(16998, 2)
                    .effect(A_ADD_PCT_MODIFIER, SPELLMOD_DAMAGE)
                    .fraction_at(self.tal.savage_fury),
                ..SpellModConfig::default()
            },
        );
    }

    /// Shredding Attacks: 6 less Energy a rank on Shred, and one less Rage a rank on Lacerate.
    fn apply_shredding_attacks(&mut self, sim: &mut Sim) {
        if self.tal.shredding_attacks == 0 {
            return;
        }
        let ladder = Ladder::talent(16966, 3);
        sim.add_static_mod(
            self.unit,
            SpellModConfig {
                class_mask: masks::SHRED,
                kind: SpellModType::PowerCostFlat,
                int_value: ladder.effect_at(1).value_at(self.tal.shredding_attacks) as i32,
                ..SpellModConfig::default()
            },
        );
        sim.add_static_mod(
            self.unit,
            SpellModConfig {
                class_mask: masks::LACERATE,
                kind: SpellModType::PowerCostFlat,
                int_value: (ladder.effect_at(2).value_at(self.tal.shredding_attacks) as i32) / 10,
                ..SpellModConfig::default()
            },
        );
    }

    /// Blood Frenzy (Primal Fury until build 70009): a combo point on a Cat builder crit and
    /// Rage on a Bear crit.
    fn apply_blood_frenzy(&mut self, sim: &mut Sim) {
        if self.tal.blood_frenzy == 0 {
            return;
        }
        let unit = self.unit;
        let proc_chance = Ladder::talent(16958, 2)
            .effect_at(1)
            .fraction_at(self.tal.blood_frenzy);
        let triggered = Ladder::ranked(&[16959]).highest();
        let action = ActionId::spell(triggered.id);

        sim.make_proc_trigger_aura(
            unit,
            &ProcTrigger {
                name: "Blood Frenzy (Cat)".to_string(),
                action_id: action.clone(),
                callback: CallbackMask::ON_SPELL_HIT_DEALT,
                class_spell_mask: masks::BUILDER,
                outcome: HitOutcome::CRIT,
                proc_chance,
                ..ProcTrigger::default()
            },
        );
        sim.make_proc_trigger_aura(
            unit,
            &ProcTrigger {
                name: "Blood Frenzy (Bear)".to_string(),
                action_id: action,
                callback: CallbackMask::ON_SPELL_HIT_DEALT,
                proc_mask: ProcMask::MELEE,
                outcome: HitOutcome::CRIT,
                proc_chance,
                ..ProcTrigger::default()
            },
        );
    }

    /// Forever repurposes Feral Instinct: Swipe hits for 10% more a rank.
    fn apply_feral_instincts(&mut self, sim: &mut Sim) {
        if self.tal.feral_instinct == 0 {
            return;
        }
        sim.add_static_mod(
            self.unit,
            SpellModConfig {
                class_mask: masks::SWIPE,
                kind: SpellModType::DamageDoneFlat,
                float_value: Ladder::talent(16947, 3)
                    .effect(A_ADD_PCT_MODIFIER, SPELLMOD_DAMAGE)
                    .fraction_at(self.tal.feral_instinct),
                ..SpellModConfig::default()
            },
        );
    }

    /// Natural Reaction, new in Forever: dodge chance, and a chance at Rage on every dodge.
    fn apply_natural_reaction(&mut self, sim: &mut Sim) {
        if self.tal.natural_reaction == 0 {
            return;
        }
        let unit = self.unit;
        let ladder = Ladder::talent(417051, 5);
        // unit.go 289: `unit.stats[stat] += amount` fuses the multiply into the add.
        let rate = crate::prepare::character::constants::DODGE_RATING_PER_DODGE_PERCENT;
        let value = ladder
            .effect(A_MOD_DODGE_PERCENT, 0)
            .value_at(self.tal.natural_reaction);
        let current = sim.unit(unit).stats[Stat::DodgeRating];
        sim.unit_mut(unit).stats[Stat::DodgeRating] = rate.mul_add(value, current);

        let proc_chance = ladder.effect_at(2).fraction_at(self.tal.natural_reaction);
        let triggered = Ladder::ranked(&[417053]).highest();
        sim.make_proc_trigger_aura(
            unit,
            &ProcTrigger {
                name: "Natural Reaction".to_string(),
                action_id: ActionId::spell(triggered.id),
                callback: CallbackMask::ON_SPELL_HIT_TAKEN,
                outcome: HitOutcome::DODGE,
                proc_chance,
                ..ProcTrigger::default()
            },
        );
    }

    /// Rend and Tear, new in Forever: +2% a rank to melee abilities against a bleeding target
    /// (3% under Forever's rules since the notes of 2 November 2026; the export carries it).
    fn apply_rend_and_tear(&mut self, sim: &mut Sim) {
        if self.tal.rend_and_tear == 0 {
            return;
        }
        for target in sim.all_units() {
            if sim.unit(target).unit_type == crate::prepare::sim::UnitType::Enemy {
                sim.add_dynamic_damage_taken_modifier(target);
            }
        }
    }

    /// Improved Shifting Power: the cooldown of Shifting Power.
    fn apply_improved_shifting_power(&mut self, sim: &mut Sim) {
        if self.tal.improved_shifting_power == 0 {
            return;
        }
        let value = Ladder::talent(1322670, 2)
            .effect(A_ADD_FLAT_MODIFIER, SPELLMOD_COOLDOWN)
            .value_at(self.tal.improved_shifting_power);
        sim.add_static_mod(
            self.unit,
            SpellModConfig {
                class_mask: masks::SHIFTING_POWER,
                kind: SpellModType::CooldownFlat,
                time_value: MILLISECOND * (value as i64),
                ..SpellModConfig::default()
            },
        );
    }

    /// Berserk, new in Forever (client 417141): 3 minute cooldown, and for 15 seconds +100%
    /// critical strike chance on the Combo Point builders.
    fn apply_berserk(&mut self, sim: &mut Sim) {
        if !self.tal.berserk {
            return;
        }
        let unit = self.unit;
        let action = ActionId::spell(417141);
        let crit_mod = sim.add_dynamic_mod(
            unit,
            SpellModConfig {
                kind: SpellModType::BonusCritPercent,
                class_mask: masks::CLAW | masks::SHRED | masks::RAKE | masks::RAVAGE,
                float_value: 100.0,
                ..SpellModConfig::default()
            },
        );
        let aura = sim.register_aura(
            unit,
            AuraConfig {
                label: "Berserk".to_string(),
                action_id: Some(action.clone()),
                duration: 15 * SECOND,
                on_gain: Some(Rc::new(move |sim: &mut Sim, _| {
                    sim.activate_spell_mod(crit_mod)
                })),
                on_expire: Some(Rc::new(move |sim: &mut Sim, _| {
                    sim.deactivate_spell_mod(crit_mod)
                })),
                ..AuraConfig::default()
            },
        );
        self.berserk_aura = Some(aura);

        // Grovekeeper Rage's 5 piece bonus takes 15 sec off the cooldown.
        let cooldown = super::items::berserk_cooldown(sim, unit);
        let timer = sim.new_timer(unit);
        let spell = self.register_spell(
            sim,
            CAT | BEAR,
            SpellConfig {
                action_id: action,
                flags: SpellFlag::NO_ON_CAST_COMPLETE | SpellFlag::APL,
                cast: CastConfig {
                    cd: Cooldown {
                        timer: Some(timer),
                        duration: cooldown,
                    },
                    ..CastConfig::default()
                },
                related_self_buff: Some(aura),
                ..SpellConfig::default()
            },
        );
        self.berserk = Some(spell);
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
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rend and Tear stays 3/6/9/12/15% a rank under Forever's rules (the notes) and 2/4/6/8/10%
    /// in the reference. The live tooltip's "20%" is the row's own base points, which the frozen
    /// data holds too, so it is not read as 4% a rank.
    #[test]
    fn rend_and_tear_keeps_the_notes_ranks() {
        for rank in 1..=5 {
            let forever = rend_and_tear_multiplier(Rules::Forever, rank);
            assert!((forever - (1.0 + 0.03 * f64::from(rank))).abs() < 1e-12);
            let reference = rend_and_tear_multiplier(Rules::GoReference, rank);
            assert!((reference - (1.0 + 0.02 * f64::from(rank))).abs() < 1e-12);
        }
        assert_eq!(Ladder::talent(1223246, 5).effect_at(1).value_at(5), 10.0);
        assert_eq!(
            crate::prepare::spelldata::must_find(1223246)
                .effect_n(1)
                .base_points,
            20.0
        );
    }

    /// The Go reference keeps the frozen rows and shares; Forever's rules read the live rows, and
    /// the attack power shares measured in game on 7 November 2026 (Ferocious Bite's keeps the
    /// notes' 25%).
    #[test]
    fn cat_rows_follow_the_rules() {
        let live = cat_rank(Rules::Forever, &RIP_RANKS).periodic_effect();
        assert_eq!(live.average(60), 19.0);
        let frozen = cat_rank(Rules::GoReference, &RIP_RANKS).periodic_effect();
        assert_eq!(frozen.average(60), 15.0);
        assert_eq!(ferocious_bite_attack_power_share(Rules::Forever), 0.037);
        assert_eq!(ferocious_bite_attack_power_share(Rules::GoReference), 0.03);
    }

    /// The shares of the Tauren druid's combat log (levels 22 to 25, client 1.60.1.70862, 7
    /// November 2026): Rake 6.5% of attack power on the hit and on each tick, Rip 0.0114 a tick for
    /// each combo point, Swipe 3% a hit. The reference keeps 5%, 1% and 5%.
    #[test]
    fn measured_shares_follow_the_rules() {
        use super::super::bear::swipe_attack_power_share;
        assert_eq!(rake_attack_power_share(Rules::Forever), 0.065);
        assert_eq!(rake_attack_power_share(Rules::GoReference), 0.05);
        assert_eq!(
            rip_attack_power_share_per_combo_point(Rules::Forever),
            0.0114
        );
        assert_eq!(
            rip_attack_power_share_per_combo_point(Rules::GoReference),
            0.01
        );
        assert_eq!(swipe_attack_power_share(Rules::Forever), 0.03);
        assert_eq!(swipe_attack_power_share(Rules::GoReference), 0.05);
    }
}
