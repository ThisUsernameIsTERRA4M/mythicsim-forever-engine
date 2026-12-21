//! Summon Hawk (1293241 to 1293527), from Go sim/hunter/summon_hawk.go: a dive bomb on the
//! rank's base plus a share of ranged attack power, a Go literal, on the melee special table,
//! which cannot miss when the client marks the rank always-hit. A landed dive bomb leaves a
//! hawk, in a free slot or else the one with the least time left: a physical dot hasted by the
//! hunter's real ranged haste, which swings once on arrival and then on every tick for a share
//! of the rank's base, on the melee special hit table without a crit roll (community #703).
//!
//! Under Forever's rules (the effect's `guardian`) a hawk swing is a guardian's auto attack, from
//! Forever's level 60 raid logs (docs/mechanics.md): a roll plus a share of the owner's ranged
//! attack power, taken through the target's armor, on a white attack table of its own (glancing
//! blows, one roll for the crit) with a crit chance of Ferocity's plus its owner's whole crit. The
//! dive bomb there takes none of its owner's damage multipliers or its spell's crit and reads the
//! owner's ranged attack power without Hunter's Mark: the same logs read the bare row on it.
use crate::{
    contracts::prepared_v2::HawkGuardian,
    core::fight::{
        melee::PhysicalOutcome, Agent, DotId, Fight, Outcome, Side, SpellId, SpellResult,
    },
};

/// The bound Summon Hawk.
#[derive(Clone, Debug)]
pub(crate) struct SummonHawk {
    base_damage: f64,
    attack_power_share: f64,
    always_hits: bool,
    /// Forever's hawk swing, if the rules give it.
    guardian: Option<HawkGuardian>,
    /// Each hawk slot's dot, in Go's slot order.
    hawks: Vec<DotId>,
}

impl SummonHawk {
    pub(crate) fn bind<A: Agent>(
        fight: &mut Fight<A>,
        base_damage: f64,
        attack_power_share: f64,
        swing_share: f64,
        always_hits: bool,
        guardian: Option<HawkGuardian>,
        hawk_spells: &[usize],
    ) -> Result<Self, String> {
        let mut hawks = Vec::new();
        for &spell in hawk_spells {
            let dot = fight
                .spells
                .get(spell)
                .and_then(|state| state.dot)
                .ok_or("a hawk spell has no dot")?;
            // Go OnSnapshot: the swing's share of the rank's base, without a spell power share.
            fight.dots[dot].tick_base = Some(base_damage * swing_share);
            hawks.push(dot);
        }
        Ok(SummonHawk {
            base_damage,
            attack_power_share,
            always_hits,
            guardian,
            hawks,
        })
    }

    /// The cast's `ApplyEffects`.
    pub(crate) fn apply<A: Agent>(&self, fight: &mut Fight<A>, spell: SpellId, target: Side) {
        let outcome = if self.always_hits {
            PhysicalOutcome::MeleeSpecialCritOnly { count: true }
        } else {
            PhysicalOutcome::MeleeSpecialHitAndCrit { count: true }
        };
        let result = if self.guardian.is_some() {
            Self::forever_dive_bomb(fight, spell, target, self, outcome)
        } else {
            // Go fuses this multiply and add on the reference arm64 build.
            let damage = self
                .attack_power_share
                .mul_add(fight.ranged_attack_power(), self.base_damage);
            fight.calc_physical_damage(spell, target, damage, outcome)
        };
        fight.deal_damage(spell, result, false);
        if !result.landed() {
            return;
        }
        let now = fight.now;
        let active = |fight: &Fight<A>, dot: DotId| fight.aura(fight.dots[dot].aura).active;
        let remaining =
            |fight: &Fight<A>, dot: DotId| fight.aura(fight.dots[dot].aura).remaining(now);
        let mut hawk = self.hawks[0];
        for &dot in &self.hawks[1..] {
            if active(fight, hawk)
                && (!active(fight, dot) || remaining(fight, dot) < remaining(fight, hawk))
            {
                hawk = dot;
            }
        }
        fight.apply_dot(hawk);
        // Go TickOnce: the swing on arrival, beside the dot's own ticks.
        fight.tick_once(hawk);
    }

    /// The dive bomb under Forever's rules: the row's base plus its share of the owner's ranged
    /// attack power stat (no Hunter's Mark), with none of the owner's damage multipliers and only
    /// the owner's crit. Forever's raid logs of 19 December 2026 read 81 plus 4% of the owner's
    /// ranged attack power (80.8 at that slope, 6,316 rank 4 hits of 607 owner pulls, every owner
    /// with Unleashed Fury 5/5 and Focused Fire 2/2), and its crit at the owner's Auto Shot crit
    /// less 1.7 with Ferocity 5/5 or none alike (19.3% of 6,607 and 1,299 dives).
    fn forever_dive_bomb<A: Agent>(
        fight: &mut Fight<A>,
        spell: SpellId,
        target: Side,
        hawk: &SummonHawk,
        outcome: PhysicalOutcome,
    ) -> SpellResult {
        let attack_power = fight.unit(Side::Player).powers.ranged_attack_power;
        let damage = hawk
            .attack_power_share
            .mul_add(attack_power, hawk.base_damage);
        let (spell_crit, ignores) = (
            fight.spells[spell].bonus_crit_percent,
            fight.spells[spell].flags.ignore_attacker_modifiers,
        );
        fight.spells[spell].bonus_crit_percent = 0.0;
        fight.spells[spell].flags.ignore_attacker_modifiers = true;
        let result = fight.calc_physical_damage(spell, target, damage, outcome);
        fight.spells[spell].bonus_crit_percent = spell_crit;
        fight.spells[spell].flags.ignore_attacker_modifiers = ignores;
        result
    }

    /// A hawk's swing. Under Forever's rules a guardian's, [`Self::guardian_swing`]; otherwise
    /// Go `CalcAndDealPeriodicSnapshotDamage` with `OutcomeMeleeSpecialHit`, the melee special
    /// table of beta reports 2695 and 2701 without a crit roll: a hawk's attacks can miss, be
    /// dodged and be parried.
    pub(crate) fn tick<A: Agent>(&self, fight: &mut Fight<A>, dot: DotId) {
        match &self.guardian {
            Some(guardian) => Self::guardian_swing(fight, dot, guardian),
            None => Self::snapshot_swing(fight, dot),
        }
    }

    /// A guardian hawk's swing, read off Forever's combat logs: the roll's average plus
    /// `attack_power_coefficient` for each point of the owner's ranged attack power, before the
    /// target's armor and the owner's damage multipliers, on a white attack table of its own
    /// (miss, dodge, parry and block in front, a glancing blow, a crit, else a hit, on one roll),
    /// with a crit chance of the spell's flat crit (Ferocity's) plus `crit_share` of the owner's
    /// crit and offset and `crit_bonus`. The owner's crit and ranged attack power are read when
    /// the hawk swings (the hawk's own logged attack power follows its owner's); the attack
    /// power is the stat's, not Hunter's Mark's, which is the target's.
    fn guardian_swing<A: Agent>(fight: &mut Fight<A>, dot: DotId, guardian: &HawkGuardian) {
        let (spell, side) = (fight.dots[dot].spell, fight.dots[dot].side);
        let (low, high) = guardian.swing_bounds();
        let roll = fight.go_roll(low, high);
        let powers = fight.unit(Side::Player).powers;
        let base = guardian
            .attack_power_coefficient
            .mul_add(powers.ranged_attack_power, roll);
        // The spell's crit is the owner's crit plus its flat bonus, so a hawk's share is the
        // difference, taken off for the roll and put back after.
        let spell_crit = fight.spells[spell].bonus_crit_percent;
        fight.spells[spell].bonus_crit_percent =
            spell_crit + guardian.crit_adjustment(powers.physical_crit_percent);
        let result = fight.calc_physical_damage(spell, side, base, PhysicalOutcome::GuardianWhite);
        fight.spells[spell].bonus_crit_percent = spell_crit;
        fight.deal_damage(spell, result, true);
    }

    fn snapshot_swing<A: Agent>(fight: &mut Fight<A>, dot: DotId) {
        let state = &fight.dots[dot];
        let (spell, side) = (state.spell, state.side);
        let mut base = state.snapshot_base;
        if state.reads_spell_power {
            base += state.bonus_coefficient * fight.bonus_damage(spell, side)
                - state.snapshot_spell_power;
        }
        let attacker =
            fight.attacker_multiplier(spell, true) * fight.dots[dot].periodic_damage_multiplier;
        let outcome = Outcome::Table(PhysicalOutcome::MeleeSpecialHit { count: true });
        let result = fight.calc_tick_damage(spell, side, base, attacker, outcome);
        fight.deal_damage(spell, result, true);
    }
}

impl HawkGuardian {
    /// The roll's bounds, a swing's average a spread either side.
    pub(crate) fn swing_bounds(&self) -> (f64, f64) {
        (
            self.swing_average * (1.0 - self.swing_spread),
            self.swing_average * (1.0 + self.swing_spread),
        )
    }

    /// What a hawk's crit chance differs from its owner's by, in percent: `crit_share` of the
    /// owner's crit and offset and `crit_bonus`, less the owner's crit the spell reads.
    pub(crate) fn crit_adjustment(&self, owner_crit_percent: f64) -> f64 {
        self.crit_share * (owner_crit_percent + self.crit_offset) + self.crit_bonus
            - owner_crit_percent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guardian() -> HawkGuardian {
        HawkGuardian {
            swing_average: 15.0,
            swing_spread: 0.2,
            attack_power_coefficient: 0.0175,
            crit_share: 1.0,
            crit_offset: 2.0,
            crit_bonus: 4.0,
        }
    }

    #[test]
    fn a_swing_rolls_its_spread_either_side_of_its_average() {
        let (low, high) = guardian().swing_bounds();
        assert!((low - 12.0).abs() < 1e-12 && (high - 18.0).abs() < 1e-12);
    }

    /// The hawk reads its owner's whole crit and offset plus its 4, less the owner's crit the
    /// spell reads: 1.0 * (20 + 2) + 4 - 20 = 6, so the spell's 20 plus 6 is 26.
    #[test]
    fn a_hawks_crit_is_its_owners_plus_its_bonus() {
        let adjustment = guardian().crit_adjustment(20.0);
        assert!((adjustment - 6.0).abs() < 1e-12);
        assert!((20.0 + adjustment - 26.0).abs() < 1e-12);
        // Without an owner crit it keeps the offset and its bonus.
        assert!((guardian().crit_adjustment(0.0) - 6.0).abs() < 1e-12);
    }

    /// A share below the whole takes that part of the owner's crit and offset: half of 22 is 11,
    /// plus 4 is 15.
    #[test]
    fn a_hawks_crit_share_scales_its_owners_crit() {
        let hawk = HawkGuardian {
            crit_share: 0.5,
            ..guardian()
        };
        assert!((20.0 + hawk.crit_adjustment(20.0) - 15.0).abs() < 1e-12);
    }
}
