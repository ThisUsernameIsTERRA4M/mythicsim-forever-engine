//! Bloom (1328621, hotfix push 113531, Forever's rules), a Restoration talent. The client text:
//! "When your Rejuvenation or Regrowth spell expires due to its duration, the target is instantly
//! healed for an amount equal to 100% of your Spirit. If either spell expires due to being
//! dispelled, the target is healed for 50% of your Spirit instead."
//!
//! Forever raid events record the heal as 1328622 and show critical heals for 150% of the
//! normal amount. Read Spirit at expiration, including for the previous recipient when the
//! healer casts on another. A Swiftmend leaves the periodic heal to bloom at expiration.
//! The sim has no dispels.

use crate::core::fight::{heals::HealBook, DotId, Fight, SpellId};

use super::super::agent::DruidAgent;

/// The talent, bound to its heal spell and the ranks of the two heals over time.
#[derive(Clone, Debug)]
pub(crate) struct Bloom {
    spell: SpellId,
    /// The prepared Spirit, which a stat aura can change.
    spirit: f64,
    /// The Rejuvenation and Regrowth spells, by client id.
    hots: Vec<i32>,
}

impl Bloom {
    pub(crate) const EXPIRY_TAG: u32 = 2;

    pub(crate) fn bind(
        fight: &Fight<DruidAgent>,
        spell_id: i32,
        spirit: f64,
        hots: &[i32],
    ) -> Result<Self, String> {
        let spell = fight
            .spells
            .iter()
            .position(|spell| spell.id.spell_id == spell_id && spell.id.tag == 0)
            .ok_or_else(|| format!("Bloom {spell_id} has no spell"))?;
        Ok(Bloom {
            spell,
            spirit,
            hots: hots.to_vec(),
        })
    }

    /// Whether the heal over time on `dot` is one Bloom follows.
    fn follows(&self, fight: &Fight<DruidAgent>, dot: DotId) -> bool {
        self.follows_spell(fight, fight.dots[dot].spell)
    }

    pub(crate) fn follows_spell(&self, fight: &Fight<DruidAgent>, spell: SpellId) -> bool {
        let id = fight.spells[spell].id.spell_id;
        self.hots.contains(&id)
    }

    /// The heal: 100% of the druid's Spirit now.
    pub(crate) fn bloom(&self, fight: &mut Fight<DruidAgent>) {
        let spirit = fight.player_spirit(self.spirit);
        fight.heal_on_tank(true);
        fight.deal_flat_heal(self.spell, spirit);
        fight.heal_on_tank(false);
    }

    /// A heal over time expiring: it blooms when its duration ran out.
    pub(crate) fn on_dot_expire(&self, fight: &mut Fight<DruidAgent>, dot: DotId) {
        if self.follows(fight, dot) && fight.fading_by_duration(fight.dots[dot].aura) {
            self.schedule_at(fight, fight.now);
        }
    }

    /// A spread cast leaves a Bloom on the previous recipient's expiration clock.
    /// Refreshing the assigned tank's heal replaces that clock.
    pub(crate) fn on_recast(&self, fight: &mut Fight<DruidAgent>, book: &HealBook, rank: usize) {
        let Some(dot) = book.heals[rank].dot else {
            return;
        };
        if !fight.has_assigned_tank()
            && self.follows(fight, dot)
            && fight.aura(fight.dots[dot].aura).active
        {
            let expires = fight.aura(fight.dots[dot].aura).expires;
            self.schedule_at(fight, expires);
        }
    }

    /// At a shared timestamp, the final periodic tick lands before the triggered heal.
    fn schedule_at(&self, fight: &mut Fight<DruidAgent>, at: i64) {
        fight.schedule_class_action(at, crate::core::fight::PRIORITY_LOW, Self::EXPIRY_TAG);
    }
}
