//! Anonymous friendly players for explicit healing rules. A normal cast addresses
//! the first ally. Upkeep considers the selected allies, never the caster.

use super::{healing::Healing, Action, Agent, Fight, Side, SpellId, PRIORITY_DOT};
use crate::rotation::Upkeep;

#[derive(Clone, Copy)]
struct Periodic {
    snapshot: f64,
    healing: Healing,
    can_crit: bool,
    period: i64,
    count: i32,
}

#[derive(Clone, Copy)]
struct Application {
    spell: SpellId,
    player: u8,
    applied: i64,
    expires: i64,
    periodic: Option<Periodic>,
}

#[derive(Default)]
pub(crate) struct FriendlyHealing {
    /// Set only while resolving the effect, including its direct heal and triggered HoTs.
    pub(crate) current: Option<u8>,
    applications: Vec<Application>,
}

impl FriendlyHealing {
    pub(super) fn reset(&mut self) {
        self.applications.clear();
        self.current = None;
    }

    pub(super) fn remaining(&self, spell: SpellId, player: u8, now: i64) -> i64 {
        self.applications
            .iter()
            .find(|a| a.spell == spell && a.player == player)
            .map_or(0, |a| (a.expires - now).max(0))
    }

    pub(super) fn next(
        &self,
        spell: SpellId,
        rule: Upkeep,
        players: u64,
        now: i64,
        eligible: impl Fn(u8) -> bool,
    ) -> Option<u8> {
        (0..39)
            .filter(|&player| players & (2_u64 << player) != 0)
            .map(|player| (self.remaining(spell, player, now), player))
            .filter(|&(left, player)| left <= rule.refresh_ns && eligible(player))
            .min()
            .map(|(_, player)| player)
    }

    fn apply(&mut self, effect: Application) -> usize {
        if let Some(slot) = self
            .applications
            .iter()
            .position(|a| a.spell == effect.spell && a.player == effect.player)
        {
            self.applications[slot] = effect;
            slot
        } else {
            self.applications.push(effect);
            self.applications.len() - 1
        }
    }

    fn apply_buff(&mut self, player: u8, spell: SpellId, duration: i64, now: i64) {
        self.apply(Application {
            spell,
            player,
            applied: now,
            expires: now + duration,
            periodic: None,
        });
    }
}

impl<A: Agent> Fight<A> {
    /// An explicitly targeted buff uses the same slots as shields and periodic heals.
    pub(crate) fn buff_friendly_player(&mut self, spell: SpellId, duration: i64) -> bool {
        let Some(player) = self.friendly.current else {
            return false;
        };
        self.friendly.apply_buff(player, spell, duration, self.now);
        if self.log.is_some() {
            self.unit_log(
                Side::Friendly(player),
                &format!(
                    "Aura gained: {}",
                    super::action_string(&self.spells[spell].id)
                ),
            );
        }
        true
    }

    pub(super) fn heal_label(&self, target: Side) -> String {
        self.label_of(self.friendly.current.map_or(target, Side::Friendly))
    }

    pub(super) fn apply_friendly_hot(
        &mut self,
        player: u8,
        dot: super::DotId,
        snapshot: f64,
        healing: Healing,
        can_crit: bool,
    ) {
        let period = self.calc_tick_period(dot);
        let state = &self.dots[dot];
        let count = state.application_ticks(period);
        // A tick alone cannot distinguish late application from early refresh.
        // Record the actual hasted window, even if the fight ends before its first tick.
        let duration = period * i64::from(count);
        let spell = state.spell;
        if self.log.is_some() && !self.spells[spell].flags.no_logs {
            self.unit_log(
                Side::Friendly(player),
                &format!(
                    "Periodic heal applied: {} for {duration}ns",
                    super::action_string(&self.spells[spell].id)
                ),
            );
        }
        let slot = self.friendly.apply(Application {
            spell,
            player,
            applied: self.now,
            expires: self.now + duration,
            periodic: Some(Periodic {
                snapshot,
                healing,
                can_crit,
                period,
                count,
            }),
        });
        self.schedule(
            self.now + period,
            PRIORITY_DOT,
            Action::FriendlyTick {
                slot,
                applied: self.now,
                number: 1,
            },
        );
    }

    pub(super) fn friendly_tick(&mut self, slot: usize, applied: i64, number: i32) {
        let effect = self.friendly.applications[slot];
        // An early refresh replaces this recipient's remaining ticks and expiration only.
        if effect.applied != applied {
            return;
        }
        let tick = effect.periodic.expect("periodic application");
        self.friendly.current = Some(effect.player);
        self.deal_heal_tick(effect.spell, tick.snapshot, tick.healing, tick.can_crit);
        if number == tick.count {
            A::friendly_hot_expired(self, effect.spell);
        } else {
            self.schedule(
                self.now + tick.period,
                PRIORITY_DOT,
                Action::FriendlyTick {
                    slot,
                    applied,
                    number: number + 1,
                },
            );
        }
        self.friendly.current = None;
    }
}
