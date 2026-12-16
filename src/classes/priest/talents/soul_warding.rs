//! Soul Warding (402000) in MythicSim's healer sims under Forever's rules: it removes Power
//! Word: Shield's 4 second cooldown, and Weakened Soul (6788, 15 seconds) is then what limits
//! the shield. A member of the party with the debuff takes no shield, so when all of them have
//! it the spell cannot be cast until one runs out or Renewed Hope cuts it away.
//!
//! The party is the five of `prepare::party_damage`, whose debuffs Renewed Hope keeps too. A raid
//! has more players than one priest can weaken, so its priest has no limit.

use crate::contracts::prepared_v2::SoulWarding as Spec;
use crate::core::fight::{Fight, SpellId};

use super::super::agent::PriestAgent;

/// The talent bound to the fight's spells.
#[derive(Clone, Debug)]
pub(crate) struct SoulWarding {
    /// By spell: a shield that leaves Weakened Soul.
    shields: Vec<bool>,
    duration: i64,
}

/// Binds the shields to the fight's spells.
pub(crate) fn bind(fight: &Fight<PriestAgent>, spec: &Spec) -> Result<SoulWarding, String> {
    if spec.members == 0 {
        return Err("Soul Warding has no one to shield".to_string());
    }
    let mut shields = vec![false; fight.spells.len()];
    for &id in &spec.shield_spell_ids {
        let spell = fight
            .spells
            .iter()
            .position(|state| state.id.spell_id == id && state.id.tag == 0)
            .ok_or_else(|| format!("Soul Warding names spell {id}, no spell"))?;
        shields[spell] = true;
    }
    Ok(SoulWarding {
        shields,
        duration: spec.duration_ns,
    })
}

impl SoulWarding {
    fn is_shield(&self, spell: SpellId) -> bool {
        self.shields.get(spell).copied().unwrap_or(false)
    }

    /// Whether `spell` is a shield and every member of the party has Weakened Soul.
    pub(crate) fn no_target_left(&self, fight: &Fight<PriestAgent>, spell: SpellId) -> bool {
        self.is_shield(spell) && fight.agent.souls.all_weakened(fight.now)
    }

    /// A shield cast by a priest without Renewed Hope, which keeps the debuffs otherwise.
    pub(crate) fn on_cast(&self, fight: &mut Fight<PriestAgent>, spell: SpellId) {
        if self.is_shield(spell) {
            let now = fight.now;
            fight.agent.souls.shield(now, self.duration);
        }
    }
}
