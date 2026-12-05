//! The warrior's own Sunder Armor (11597), from Go sim/warrior/sunder_armor.go: a special hit
//! roll without damage; a landed hit activates the debuff and adds a stack, a miss refunds
//! rage. The debuff bids its stacks in the target's major armor category, which sets the
//! target's armor.
//!
//! Under Forever's rules the cast never waits on the category. In public Forever combat logs
//! (December 2026, 28 dungeon reports with both debuffs) warriors cast Sunder Armor 73 times on
//! targets under Expose Armor: each cast went through (the hit rolled, with misses,
//! dodges and parries logged) and none applied, stacked or refreshed the debuff. So the cast
//! lands its hit, threat and on-hit effects whatever holds the category, and stacks the debuff
//! only where it may: the warrior's own debuff, an empty category, or the raid's Sunder Armor,
//! which is the same debuff in the game.

use crate::core::fight::{melee::PhysicalOutcome, Agent, AuraRef, Fight, Side, SpellId};

#[derive(Clone, Copy, Debug)]
pub(crate) struct SunderArmor {
    pub(crate) aura: AuraRef,
    /// The target's major armor category, unless a stronger permanent member holds it for good
    /// (the raid's Expose Armor), when no landed cast changes the target's armor.
    pub(crate) category: Option<usize>,
    /// The raid's Sunder Armor, which a landed cast stacks while it holds the category.
    pub(crate) raid: Option<AuraRef>,
    /// Forever's rules (`forever_cast`); the reference's otherwise.
    pub(crate) forever: bool,
    /// The client's flat threat, and the share of the spell's melee attack power the cast adds
    /// to it (patch 185, upstream's in-game captures). A share of 0 keeps the registered flat
    /// threat.
    pub(crate) flat_threat: f64,
    pub(crate) threat_per_attack_power: f64,
}

/// Go `CanApplySunderAura`: the warrior's own debuff up or the category empty.
fn can_apply<A: Agent>(fight: &Fight<A>, params: SunderArmor, category: usize) -> bool {
    fight.aura(params.aura).active || fight.exclusive_active(category).is_none()
}

/// Whether the cast is available: always under Forever's rules, else Go `CanApplySunderAura`.
pub(crate) fn condition<A: Agent>(fight: &Fight<A>, params: SunderArmor) -> bool {
    params.forever
        || params
            .category
            .is_some_and(|category| can_apply(fight, params, category))
}

/// The debuff a landed cast stacks, if any: the warrior's own where Go `CanApplySunderAura`
/// allows it, or under Forever's rules the raid's Sunder Armor holding the category.
fn stacked<A: Agent>(fight: &Fight<A>, params: SunderArmor) -> Option<AuraRef> {
    if !params.forever {
        // The reference casts only where it may apply.
        return Some(params.aura);
    }
    let category = params.category?;
    match fight.exclusive_active(category) {
        None => Some(params.aura),
        Some(_) if fight.aura(params.aura).active => Some(params.aura),
        Some((holder, _)) if Some(holder) == params.raid => Some(holder),
        Some(_) => None,
    }
}

/// The cast's `ApplyEffects`.
pub(crate) fn apply<A: Agent>(
    fight: &mut Fight<A>,
    spell: SpellId,
    target: Side,
    params: SunderArmor,
) {
    if params.threat_per_attack_power != 0.0 {
        // Go's arm64 build fuses this multiply and add. The cast overwrites the flat threat, as
        // Go does, whatever a spell mod had made of it.
        fight.spells[spell].flat_threat_bonus = params
            .threat_per_attack_power
            .mul_add(fight.melee_attack_power(), params.flat_threat);
    }
    let outcome = PhysicalOutcome::MeleeSpecialHit { count: true };
    let result = fight.calc_physical_outcome(spell, target, outcome);
    if result.landed() {
        if let Some(aura) = stacked(fight, params) {
            fight.activate_aura(aura);
            if fight.aura(aura).active {
                fight.add_stack(aura);
            }
        }
    } else {
        fight.issue_refund(spell);
    }
    fight.deal_damage(spell, result, false);
}
