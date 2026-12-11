//! Life Tap (11689), from Go sim/warlock/lifetap.go: (base + Spirit) times one plus Improved
//! Life Tap, spent as health and gained as mana. No damage modifier touches either side.
//! Demonheart Raiment's 5 piece bonus raises the mana alone. Demonic Energies gives the summoned
//! demon a share of the mana gained.

use crate::{
    contracts::prepared_v2::ActionId,
    core::fight::{Agent, Fight, Side},
};

#[derive(Clone, Copy, Debug)]
pub(crate) struct LifeTap {
    base_amount: f64,
    mana_multiplier: f64,
    /// The set bonus's added share of the mana, which leaves the health spent alone.
    mana_bonus: f64,
    /// The prepared Spirit, which a stat aura can change.
    spirit: f64,
    metrics: usize,
    /// The demon's share and its mana metrics.
    pet: Option<(f64, usize)>,
}

/// Go reads Spirit at each cast, which a stat aura such as an on-use trinket's can change.
#[allow(clippy::too_many_arguments)]
pub(crate) fn bind<A: Agent>(
    fight: &mut Fight<A>,
    spell_id: i32,
    base_amount: f64,
    mana_multiplier: f64,
    mana_bonus: f64,
    spirit: f64,
    pet_mana_share: f64,
    demon: Option<Side>,
    no_threat: bool,
) -> LifeTap {
    let id = ActionId {
        spell_id,
        ..ActionId::default()
    };
    let metrics = fight.new_mana_metrics(id.clone());
    fight.resources[metrics].no_threat = no_threat;
    // Go registers each demon's metrics with the spell; only the summoned one is simulated.
    let pet = demon
        .filter(|_| pet_mana_share > 0.0)
        .map(|demon| (pet_mana_share, fight.new_mana_metrics_of(demon, id)));
    if let Some((_, pet_metrics)) = pet {
        fight.resources[pet_metrics].no_threat = no_threat;
    }
    LifeTap {
        base_amount,
        mana_multiplier,
        mana_bonus,
        spirit,
        metrics,
        pet,
    }
}

impl LifeTap {
    pub(crate) fn health_cost<A: Agent>(&self, fight: &Fight<A>) -> f64 {
        (self.base_amount + fight.player_spirit(self.spirit)) * self.mana_multiplier
    }

    pub(crate) fn apply<A: Agent>(&self, fight: &mut Fight<A>) {
        let health = self.health_cost(fight);
        let mana = health * (1.0 + self.mana_bonus);
        if fight.hellfire_health_floor && !is_levelling(fight) {
            fight.book_covered_health(health);
        } else {
            fight.remove_health(health);
        }
        fight.add_mana(mana, self.metrics);
        if let Some((share, metrics)) = self.pet {
            fight.add_mana(mana * share, metrics);
        }
    }
}

/// MythicSim runs characters below the level cap solo.
pub(crate) fn is_levelling<A: Agent>(fight: &Fight<A>) -> bool {
    fight.config.player_level < crate::prepare::levels::MAX_LEVEL
}
