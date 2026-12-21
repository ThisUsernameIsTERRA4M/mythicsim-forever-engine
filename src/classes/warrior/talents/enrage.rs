//! Enrage (12317, buff 12880), from Go sim/warrior/talents_fury.go `registerEnrage`: a landed
//! hit taken that dealt damage enrages at a chance, a spell batch window later. The aura
//! raises physical damage done through a spell modifier while it holds its own exclusive
//! category.

use crate::core::fight::{Agent, AuraRef, Fight, ModId, SpellResult, PRIORITY_DOT};

/// The class periodic tag of the delayed handler.
pub(crate) const PERIODIC_TAG: u32 = 3;
/// Keep the strength of each queued hit, even when several land in one batch.
pub(crate) const CRITICAL_TAG: u32 = 6;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Enrage {
    pub(crate) trigger: AuraRef,
    pub(crate) aura: AuraRef,
    pub(crate) proc_chance: f64,
    pub(crate) normal_bonus: f64,
    pub(crate) critical_bonus: Option<f64>,
    pub(crate) strong: bool,
    /// Go `AttachSpellMod`: physical damage done.
    pub(crate) damage_mod: ModId,
}

/// The trigger's OnSpellHitTaken.
pub(crate) fn on_hit_taken<A: Agent>(fight: &mut Fight<A>, params: Enrage, result: &SpellResult) {
    if !result.landed() || result.damage == 0.0 {
        return;
    }
    let critical = result.crit() && params.critical_bonus.is_some();
    if !critical
        && params.proc_chance != 1.0
        && fight.random_for_aura(params.trigger) > params.proc_chance
    {
        return;
    }
    fight.start_class_periodic(
        if critical { CRITICAL_TAG } else { PERIODIC_TAG },
        crate::core::fight::SPELL_BATCH_WINDOW,
        1,
        PRIORITY_DOT,
    );
}

/// A normal proc cannot replace or extend the stronger buff with at least 3s left.
fn can_replace(strong: bool, critical: bool, remaining: i64) -> bool {
    !strong || critical || remaining < 3 * crate::core::time::NS_PER_SECOND
}

impl Enrage {
    pub(crate) fn apply<A: Agent>(&mut self, fight: &mut Fight<A>, critical: bool) {
        let remaining = fight.aura(self.aura).remaining(fight.now);
        if !can_replace(self.strong, critical, remaining) {
            return;
        }
        // One aura and one modifier. Update the active value on a change of
        // strength because refreshing the aura does not rerun its gain callback.
        if self.strong != critical {
            self.strong = critical;
            let bonus = if critical {
                self.critical_bonus.expect("critical Enrage is bound")
            } else {
                self.normal_bonus
            };
            fight.update_mod_value(self.damage_mod, bonus);
        }
        fight.activate_aura(self.aura);
    }
}

#[cfg(test)]
mod tests {
    use super::can_replace;
    use crate::core::time::NS_PER_SECOND;

    #[test]
    fn weaker_enrage_must_wait_until_strictly_below_three_seconds() {
        let limit = 3 * NS_PER_SECOND;
        assert!(!can_replace(true, false, limit));
        assert!(!can_replace(true, false, limit + 1));
        assert!(can_replace(true, false, limit - 1));
        assert!(can_replace(true, false, 0));
        assert!(can_replace(true, true, limit + 1));
        assert!(can_replace(false, true, limit + 1));
        assert!(can_replace(false, false, limit + 1));
    }
}
