//! Mortal Strike (21553), from Go sim/warrior/talents_arms.go `registerMortalStrike`: the
//! client base on normalized main hand damage, on the weapon special table, refunded on a miss.

use crate::core::fight::{melee::PhysicalOutcome, Agent, Fight, Side, SpellId};

pub(crate) fn apply<A: Agent>(
    fight: &mut Fight<A>,
    spell: SpellId,
    target: Side,
    base_damage: f64,
    weapon_share: f64,
) {
    let attack_power = fight.melee_attack_power();
    let weapon = fight.mh_normalized_weapon_damage(attack_power);
    let base = strike_base(base_damage, weapon_share, weapon);
    let outcome = PhysicalOutcome::MeleeWeaponSpecialHitAndCrit { count: true };
    let result = fight.calc_physical_damage(spell, target, base, outcome);
    fight.deal_damage(spell, result, false);
    if !result.landed() {
        fight.issue_refund(spell);
    }
}

/// The strike before its rolls: a weapon percent scales the rank's flat damage with the weapon's,
/// as Holy Strike's does. Without one (the Go reference's share of 1) the two just add.
fn strike_base(base_damage: f64, weapon_share: f64, weapon: f64) -> f64 {
    weapon_share * (base_damage + weapon)
}

#[cfg(test)]
mod tests {
    use super::strike_base;

    #[test]
    fn the_weapon_percent_scales_the_flat_damage() {
        assert_eq!(strike_base(160.0, 1.5, 200.0), 540.0);
        assert_eq!(strike_base(160.0, 1.0, 200.0), 360.0);
    }
}
