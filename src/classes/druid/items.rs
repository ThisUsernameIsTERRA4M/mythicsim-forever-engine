//! The Insight enchant and Druid set bonuses from Go sim/druid/item_sets.go: Feralheart
//! Raiment's four piece Nature's Bounty and Symbols of Unending Life's three piece finisher
//! refund. Each proc's handler runs one spell batch window later.

use crate::{
    contracts::prepared_v2::ActionId,
    core::fight::{AuraRef, Fight, ResourceKind, SpellId, SpellResult, PRIORITY_REGEN},
};

use super::{agent::DruidAgent, prepare::heals};

/// Enchant Weapon - Insight (8216). Forever logs place the Spirit gain on the
/// Rejuvenation or Wild Growth cast. Regrowth already rolls on its direct heal.
#[derive(Clone, Copy)]
pub(crate) struct Insight {
    trigger: AuraRef,
    proc: usize,
}

impl Insight {
    pub(crate) const LABEL: &'static str = "Enchant Weapon - Insight";

    pub(crate) fn bind(fight: &mut Fight<DruidAgent>) -> Result<Self, String> {
        let trigger = fight.player_aura(Self::LABEL)?;
        let crate::core::fight::AuraBehavior::SpellDataStatProc(proc) =
            fight.aura(trigger).behavior
        else {
            return Err("Insight needs a spell data stat proc".into());
        };
        let state = &mut fight.spell_stat_procs[proc];
        if !state.heals || state.casts || state.require_damage {
            return Err("Insight needs its healing listener".into());
        }
        // The copied heal and the expiration heal give no extra rolls. Leave
        // the other listeners of these two direct heals intact.
        for (spell, heard) in fight.spells.iter().zip(&mut state.trigger_spells) {
            if matches!(spell.id.spell_id, heals::SWIFTMEND | heals::BLOOM) {
                *heard = false;
            }
        }
        Ok(Self { trigger, proc })
    }

    pub(crate) fn on_application(self, fight: &mut Fight<DruidAgent>, spell: SpellId) {
        let id = fight.spells[spell].id.spell_id;
        if (heals::REJUVENATION.contains(&id) || heals::WILD_GROWTH.contains(&id))
            && fight.aura(self.trigger).active
        {
            fight.spell_stat_proc_callback(self.trigger, self.proc, Some(spell), None);
        }
    }
}

/// Go `OutcomeMiss | OutcomeDodge | OutcomeBlock | OutcomeParry`.
const OUTCOME_AVOIDED: u16 = 1 | (1 << 6) | (1 << 9) | (1 << 8);
/// Go `OutcomeLanded`.
use crate::core::fight::OUTCOME_LANDED;

/// The delayed Rage proc's spell: the target's swing, which has no spell of the player's.
const TARGET_SWING: SpellId = usize::MAX;

fn mask(len: usize, spells: &[usize]) -> Vec<bool> {
    let mut mask = vec![false; len];
    for &spell in spells {
        if let Some(slot) = mask.get_mut(spell) {
            *slot = true;
        }
    }
    mask
}

/// Nature's Bounty: 2% to restore mana on a spell's cast, energy on a landed white hit, or Rage
/// when a melee attack strikes the druid.
#[derive(Clone, Debug)]
pub(crate) struct NaturesBounty {
    aura: AuraRef,
    proc_chance: f64,
    labels: [String; 3],
    amounts: [f64; 3],
    mana_spells: Vec<bool>,
    energy_spells: Vec<bool>,
    /// The energy's periodic energize ticks and their period; no ticks gives it at once.
    energy_ticks: i32,
    energy_period: i64,
    metrics: [usize; 3],
}

/// The class action tag of Nature's Bounty's energize tick.
pub(crate) const BOUNTY_ENERGY_TAG: u32 = 1;

/// The exported parameters.
pub(crate) struct BountyParams<'a> {
    pub(crate) aura: &'a str,
    pub(crate) proc_chance: f64,
    pub(crate) labels: [&'a str; 3],
    pub(crate) amounts: [f64; 3],
    pub(crate) mana_spells: &'a [usize],
    pub(crate) energy_spells: &'a [usize],
    pub(crate) energy_ticks: i32,
    pub(crate) energy_period: i64,
    pub(crate) metrics_action_id: &'a ActionId,
}

/// Go registers the mana, energy and Rage metrics in that order.
pub(crate) fn bind_bounty(
    fight: &mut Fight<DruidAgent>,
    params: BountyParams,
) -> Result<NaturesBounty, String> {
    let aura = fight.player_aura(params.aura)?;
    let id = params.metrics_action_id;
    let mana = fight.new_resource_metrics(id.clone(), ResourceKind::Mana);
    let energy = fight.new_resource_metrics(id.clone(), ResourceKind::Energy);
    let rage = fight.new_resource_metrics(id.clone(), ResourceKind::Rage);
    let len = fight.spells.len();
    Ok(NaturesBounty {
        aura,
        proc_chance: params.proc_chance,
        labels: params.labels.map(str::to_string),
        amounts: params.amounts,
        mana_spells: mask(len, params.mana_spells),
        energy_spells: mask(len, params.energy_spells),
        energy_ticks: params.energy_ticks,
        energy_period: params.energy_period,
        metrics: [mana, energy, rage],
    })
}

impl NaturesBounty {
    fn roll(&self, fight: &mut Fight<DruidAgent>, which: usize) -> bool {
        let label = self.labels[which].clone();
        fight.random(&label) <= self.proc_chance
    }

    /// The mana trigger's `OnCastComplete`.
    pub(crate) fn on_cast_complete(&self, fight: &mut Fight<DruidAgent>, spell: SpellId) {
        if !self.mana_spells[spell] || !self.roll(fight, 0) {
            return;
        }
        let result = SpellResult {
            armor_multiplier: 0.0,
            target: crate::core::fight::Side::Player,
            attacker: fight.spells[spell].caster,
            outcome: 0,
            damage: 0.0,
            threat: 0.0,
        };
        fight.schedule_delayed_proc(self.aura, spell, result);
    }

    /// The energy trigger's `OnSpellHitDealt`.
    pub(crate) fn on_spell_hit_dealt(
        &self,
        fight: &mut Fight<DruidAgent>,
        spell: SpellId,
        result: &SpellResult,
    ) {
        if !self.energy_spells[spell] || result.outcome & OUTCOME_LANDED == 0 {
            return;
        }
        if !self.roll(fight, 1) {
            return;
        }
        fight.schedule_delayed_proc(self.aura, spell, *result);
    }

    /// The Rage trigger's `OnSpellHitTaken` for the target's melee swing.
    pub(crate) fn on_enemy_hit_taken(&self, fight: &mut Fight<DruidAgent>, result: &SpellResult) {
        if !self.roll(fight, 2) {
            return;
        }
        fight.schedule_delayed_proc(self.aura, TARGET_SWING, *result);
    }

    /// The handlers, told apart by the spell that procced them.
    pub(crate) fn on_delayed_proc(&self, fight: &mut Fight<DruidAgent>, spell: SpellId) {
        if spell == TARGET_SWING {
            if fight.rage.is_some() {
                fight.add_rage(self.amounts[2], self.metrics[2]);
            }
        } else if self.energy_spells[spell] {
            if self.energy_ticks > 0 {
                self.start_energize(fight);
            } else if fight.energy.is_some() {
                fight.add_energy(self.amounts[1], self.metrics[1]);
            }
        } else if fight.has_mana_bar() {
            fight.add_mana(self.amounts[0], self.metrics[0]);
        }
    }
}

impl NaturesBounty {
    /// The periodic energize (re)starts: every tick left again, the first a period from now.
    /// The aura (27784) does not stack, so a proc while it ticks replaces it.
    fn start_energize(&self, fight: &mut Fight<DruidAgent>) {
        if let Some(pending) = fight.agent.bounty_energy_tick.take() {
            fight.queue.cancel(pending);
        }
        fight.agent.bounty_energy_left = self.energy_ticks;
        let at = fight.now + self.energy_period;
        fight.agent.bounty_energy_tick =
            Some(fight.schedule_class_action(at, PRIORITY_REGEN, BOUNTY_ENERGY_TAG));
    }

    /// One tick of the energize: its energy for a druid with an energy bar, then the next.
    pub(crate) fn energy_tick(&self, fight: &mut Fight<DruidAgent>) {
        fight.agent.bounty_energy_tick = None;
        if fight.energy.is_some() {
            fight.add_energy(self.amounts[1], self.metrics[1]);
        }
        fight.agent.bounty_energy_left -= 1;
        if fight.agent.bounty_energy_left > 0 {
            let at = fight.now + self.energy_period;
            fight.agent.bounty_energy_tick =
                Some(fight.schedule_class_action(at, PRIORITY_REGEN, BOUNTY_ENERGY_TAG));
        }
    }
}

/// Symbols of Unending Life's finisher refund: energy when Ferocious Bite or Rip misses, is
/// dodged, blocked or parried.
#[derive(Clone, Debug)]
pub(crate) struct UnendingLifeRefund {
    aura: AuraRef,
    energy: f64,
    spells: Vec<bool>,
    metrics: usize,
}

pub(crate) fn bind_unending_life(
    fight: &mut Fight<DruidAgent>,
    aura: &str,
    energy: f64,
    spells: &[usize],
    metrics_action_id: &ActionId,
) -> Result<UnendingLifeRefund, String> {
    let aura = fight.player_aura(aura)?;
    let metrics = fight.new_resource_metrics(metrics_action_id.clone(), ResourceKind::Energy);
    Ok(UnendingLifeRefund {
        aura,
        energy,
        spells: mask(fight.spells.len(), spells),
        metrics,
    })
}

impl UnendingLifeRefund {
    pub(crate) fn on_spell_hit_dealt(
        &self,
        fight: &mut Fight<DruidAgent>,
        spell: SpellId,
        result: &SpellResult,
    ) {
        if self.spells[spell] && result.outcome & OUTCOME_AVOIDED != 0 {
            fight.schedule_delayed_proc(self.aura, spell, *result);
        }
    }

    pub(crate) fn on_delayed_proc(&self, fight: &mut Fight<DruidAgent>) {
        fight.add_energy(self.energy, self.metrics);
    }
}
