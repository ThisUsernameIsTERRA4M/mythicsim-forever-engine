//! Cannonball Runner's Scarlet Cannon under Forever's rules (`prepare/forever_cannon.rs`): the
//! trinket's use summons a guardian for 10 sec that begins its first Cannon Fire shortly after it
//! appears and chain casts it, each cast beginning a fixed delay after the last one ends, with no
//! cast it would not live to finish. Each Cannon Fire lands a rolled Holy hit on every target
//! (the row hits every enemy within 5 yd of its destination) that rolls no hit, only a crit.

use crate::contracts::prepared_v2::Effect;

use super::{Agent, Fight, Side, SpellId};

/// The bound use and its cannon's rotation.
#[derive(Clone, Debug)]
pub(crate) struct Cannon {
    /// The simulated pet that is the cannon.
    pub(crate) pet: Side,
    pub(crate) duration: i64,
    pub(crate) cannon_fire: SpellId,
    pub(crate) first_cast_delay: i64,
    pub(crate) recast_delay: i64,
    /// When the cannon begins its next cast.
    pub(crate) next_cast: i64,
}

impl<A: Agent> Fight<A> {
    /// Bind the use to the simulated summoned cannon and its Cannon Fire.
    pub(crate) fn bind_cannon(&mut self, effect: &Effect) -> Result<(), String> {
        let Effect::ScarletCannon {
            pet,
            duration_ns,
            cannon_fire_spell_id,
            first_cast_delay_ns,
            recast_delay_ns,
            ..
        } = effect
        else {
            return Ok(());
        };
        let Some(side) = self.pet_sides().into_iter().find(|&side| {
            let active = self.active_pet(side);
            active.summoned && active.label == *pet
        }) else {
            return Err(format!("{pet} is not a simulated summoned pet"));
        };
        let cannon_fire = self
            .spells
            .iter()
            .position(|spell| {
                spell.caster == side
                    && spell.id.spell_id == *cannon_fire_spell_id
                    && spell.id.tag == 0
            })
            .ok_or_else(|| format!("Cannon Fire {cannon_fire_spell_id} is not registered"))?;
        if *first_cast_delay_ns < 0 || *recast_delay_ns < 0 {
            return Err("the cannon's delays are negative".to_string());
        }
        self.cannon = Some(Cannon {
            pet: side,
            duration: *duration_ns,
            cannon_fire,
            first_cast_delay: *first_cast_delay_ns,
            recast_delay: *recast_delay_ns,
            next_cast: 0,
        });
        Ok(())
    }

    /// The use: summon the cannon for its stay; its first cast begins after the first delay.
    pub(crate) fn cannon_summon(&mut self) {
        let cannon = self.cannon.as_mut().expect("the cannon is bound");
        cannon.next_cast = self.now + cannon.first_cast_delay;
        let (side, duration, next_cast) = (cannon.pet, cannon.duration, cannon.next_cast);
        self.summon_pet(side, duration);
        self.wait_until_of(side, next_cast);
    }

    /// The cannon's rotation: Cannon Fire once its delay has passed, if the cast ends while the
    /// cannon stays; the next cast begins the recast delay after this one ends.
    pub(crate) fn cannon_rotation(&mut self, side: Side) {
        let cannon = self.cannon.clone().expect("the cannon is bound");
        if self.now < cannon.next_cast {
            self.wait_until_of(side, cannon.next_cast);
            return;
        }
        let spell = cannon.cannon_fire;
        let cast_end = self.now
            + self.apply_cast_speed_for_spell(self.spells[spell].default_cast.cast_time, spell);
        let disabled_at = self.active_pet(side).disabled_at;
        if cast_end > disabled_at || !self.can_cast(spell) {
            self.wait_until_of(side, disabled_at.max(self.now));
            return;
        }
        if let Some(cannon) = self.cannon.as_mut() {
            cannon.next_cast = cast_end + cannon.recast_delay;
        }
        self.cast(spell, Side::Target);
    }

    /// Cannon Fire's hit: on every target in unit index order, a rolled base damage that rolls
    /// no hit, only the crit.
    pub(crate) fn cannon_fire(&mut self, spell: SpellId, min: f64, max: f64) {
        for position in 0..self.targets.len() {
            let base = self.go_roll(min, max);
            let result = self.calc_damage_with(
                spell,
                Side::target(position),
                base,
                super::Outcome::MagicCrit,
            );
            self.deal_damage(spell, result, false);
        }
    }
}
