//! Power Infusion (10060), from Go sim/priest/talents_discipline.go `applyPowerInfusion`: a
//! cooldown the priest casts on itself, activating the client-parsed Power Infusions aura. What
//! the aura multiplies, the damage of the schools its mask names and the healing the priest
//! deals, belongs to every copy of it and is the fight's (`core/fight/power_infusion.rs`).

use crate::core::fight::{raid::Gift, AuraRef, Fight};

use super::super::agent::PriestAgent;

#[derive(Clone, Debug)]
pub(crate) struct PowerInfusion {
    pub(crate) aura: AuraRef,
    /// Whether a cast on another member lands on the priest too.
    pub(crate) also_on_caster: bool,
}

pub(crate) fn bind(
    fight: &mut Fight<PriestAgent>,
    aura: &str,
    also_on_caster: bool,
) -> Result<PowerInfusion, String> {
    Ok(PowerInfusion {
        aura: fight.player_aura(aura)?,
        also_on_caster,
    })
}

impl PowerInfusion {
    /// The cast's `ApplyEffects`, on another member when a raid assigns it one. Since the hotfixes
    /// of 15 December 2026 "this talent now also always applies its effect to the Priest as well
    /// as the Priest's target" (effects 1379273 and 1379274 of 10060, push 115007).
    pub(crate) fn apply(&self, fight: &mut Fight<PriestAgent>) {
        let duration = fight.aura(self.aura).duration;
        if !fight.give(Gift::PowerInfusion, duration) || self.also_on_caster {
            fight.activate_aura(self.aura);
        }
    }
}
