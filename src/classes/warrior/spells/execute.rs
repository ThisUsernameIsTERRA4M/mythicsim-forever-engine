//! Execute (20662), from Go sim/warrior/execute.go: after its cost, it spends the rage left,
//! up to what the bar could hold beyond the cost, for damage per point. The extra spend is
//! credited to the cost's metrics without counting an event.
//!
//! The Go reference spends the extra rage before the roll and refunds its share of the cost
//! when the Execute is avoided. Under Forever's rules an Execute that misses, is dodged or
//! parried costs its base rage alone: the extra rage stays with the warrior and none of the
//! cost comes back. In raw combat logs of client 1.60.1.70862, 36 avoided Executes from 14
//! warriors all keep the pool, for example 46.9 rage to 37.9 after a parry and one Bloodrage
//! tick at a cost of 10.
//!
//! Under Forever's rules the cast also makes an attack of its own before the damage, and each
//! of the two that lands rolls the party's Windfury Totem (`cast_attack_rolls_windfury_totem`).
//! Between the hotfixes of 14 and 16 November 2026 the totem's strike followed 267 of 846 landed
//! Executes (31.6%, where one roll gives 20%) and 35 of 185 dodged ones. The hotfixes of 16
//! November 2026 removed that extra attempt, and live hotfix push 114313 (20 November 2026, which
//! put Suppress Weapon Procs on the cast rows) brought it back.
//!
//! Public logs on forever.warcraftlogs.com of 6 and 7 December 2026 (client 1.60.1.71309; the
//! 320 newest dungeon reports, 101 warriors in 76 of them who each had 20 or more landed Mortal
//! Strikes or Bloodthirsts and a totem strike), counted on strikes with no other swing or
//! ability of the warrior within 150 ms and no killing blow, a strike of the totem (10610, 10608
//! or 8516) within 150 ms counting as a proc:
//!
//! - Mortal Strike and Bloodthirst, landed: 1,398 of 10,531 (13.3%, the totem not always up).
//! - Execute's damage (20647), landed: 1,300 of 4,762 (27.3%). Each warrior's own rate on the
//!   row above predicts 708 for one roll and 1,295 for two.
//! - Execute's damage, missed, dodged or parried: 44 of 353, where one roll predicts 55: the
//!   cast's attack still rolls when the damage is avoided.
//! - The same window one second later holds a strike after 31 of the 4,762.
//!
//! The cast's attack rolls the special attack table here. The counts do not settle whether it
//! can be avoided: 1,300 sits on the two roll figure with no avoidance, and 44 under it.

use crate::core::fight::{melee::PhysicalOutcome, Agent, Fight, Side, SpellId};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Execute {
    pub(crate) base_damage: f64,
    pub(crate) damage_per_rage: f64,
    pub(crate) extra_rage_on_landed: bool,
    pub(crate) cast_attack_rolls_windfury_totem: bool,
}

pub(crate) fn apply<A: Agent>(fight: &mut Fight<A>, spell: SpellId, target: Side, params: Execute) {
    let max = fight.maximum_rage() - fight.current_cost(spell);
    let extra = fight.current_rage().min(max);
    let metrics = fight.spells[spell]
        .mana_metrics
        .expect("Execute has rage metrics");
    if !params.extra_rage_on_landed {
        fight.spend_rage(extra, metrics);
        fight.resources[metrics].events -= 1;
    }
    if params.cast_attack_rolls_windfury_totem {
        fight.windfury_cast_attack(spell, target);
    }
    // Go's arm64 build fuses this multiply and add.
    let base = params.damage_per_rage.mul_add(extra, params.base_damage);
    let outcome = PhysicalOutcome::MeleeSpecialHitAndCrit { count: true };
    let result = fight.calc_physical_damage(spell, target, base, outcome);
    if params.extra_rage_on_landed {
        if result.landed() {
            fight.spend_rage(extra, metrics);
            fight.resources[metrics].events -= 1;
        }
        fight.deal_damage(spell, result, false);
        return;
    }
    fight.deal_damage(spell, result, false);
    if !result.landed() {
        fight.issue_refund(spell);
    }
}
