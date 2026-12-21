//! MythicSim's Forever results: what gives the mana the regular ticks carry. "Regen while
//! casting" is MP5 and the share of Spirit regeneration that talents and buffs let continue, and
//! players asked which of them gives it (MythicSim's Discord, December 2026, WizardXeze). Each
//! source here names an item, buff, consumable or talent with the MP5 or the share it adds; the runtime
//! splits the regeneration rows' mana between them. Attribution only: nothing simulated reads it.

use super::env::Environment;
use super::items;
use super::mp5_sources;
use super::sim::{AuraId, Sim, UnitId};
use super::spelldata::Ladder;
use super::stats::Stat;
use crate::contracts::prepared_v2::{ActionId, ManaRegenSource, Mp5Source};

/// MP5 and the share of Spirit regeneration that continues while casting.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Regen {
    pub(crate) mp5: f64,
    pub(crate) casting: f64,
}

/// What the units' mana regeneration comes from, noted while the request is built.
#[derive(Clone, Debug, Default)]
pub(crate) struct RegenNotes {
    /// Talents, consumables and weapon oils, which change the character itself.
    flat: Vec<(UnitId, ActionId, Regen)>,
    /// What each aura switched on since the reset changed, its own nested activations left out.
    pub(crate) auras: Vec<(AuraId, Regen)>,
}

impl Sim {
    /// The client row of a talent that lets `share` of the Spirit regeneration continue while
    /// casting.
    pub(crate) fn add_talent_casting_regen(&mut self, unit: UnitId, talent: &Ladder, share: f64) {
        self.unit_mut(unit).pseudo_stats.spirit_regen_rate_casting += share;
        let regen = Regen {
            casting: share,
            ..Regen::default()
        };
        self.regen_notes
            .flat
            .push((unit, ActionId::spell(talent.highest().id), regen));
    }

    /// The MP5 of a consumable or a weapon oil, already added to the character.
    pub(crate) fn note_item_mp5(&mut self, unit: UnitId, item: i32, mp5: f64) {
        if mp5 > 0.0 {
            let regen = Regen {
                mp5,
                ..Regen::default()
            };
            self.regen_notes
                .flat
                .push((unit, ActionId::item(item), regen));
        }
    }

    fn regen_of(&self, aura: AuraId) -> Regen {
        let unit = self.unit(self.aura(aura).unit);
        Regen {
            mp5: unit.stats[Stat::MP5],
            casting: unit.pseudo_stats.spirit_regen_rate_casting,
        }
    }

    /// The unit's regeneration as `aura` goes up, and the auras noted by then.
    pub(crate) fn regen_before(&self, aura: AuraId) -> (Regen, usize) {
        (self.regen_of(aura), self.regen_notes.auras.len())
    }

    /// Notes what `aura` changed as it went up.
    pub(crate) fn note_aura_regen(&mut self, aura: AuraId, (before, mark): (Regen, usize)) {
        let after = self.regen_of(aura);
        if after == before {
            return;
        }
        let unit = self.aura(aura).unit;
        let mut own = Regen {
            mp5: after.mp5 - before.mp5,
            casting: after.casting - before.casting,
        };
        for (nested, regen) in &self.regen_notes.auras[mark..] {
            if self.aura(*nested).unit == unit {
                own.mp5 -= regen.mp5;
                own.casting -= regen.casting;
            }
        }
        self.regen_notes.auras.push((aura, own));
    }
}

/// Brilliant, Lesser and Minor Mana Oil: the imbue's enchanting spell and the oil's item.
const MANA_OILS: [(i32, i32); 3] = [(25123, 20748), (25120, 20747), (25118, 20745)];

/// The oil a weapon imbue names; any other action is its own.
fn named(mut id: ActionId) -> ActionId {
    if let Some((_, oil)) = MANA_OILS.iter().find(|(imbue, _)| *imbue == id.item_id) {
        id = ActionId::item(*oil);
    }
    id
}

/// The sources of the player's mana regeneration under Forever's rules, without the totems
/// `booked` already gives rows of their own. `stat_auras` are the auras the stat combinations
/// follow: a source that comes and goes is one.
pub(crate) fn export(
    env: &Environment,
    stat_auras: &[String],
    booked: &[Mp5Source],
) -> Vec<ManaRegenSource> {
    let player = env.player;
    if !env.sim.unit(player).mana_bar.enabled {
        return Vec::new();
    }
    let mut sources: Vec<ManaRegenSource> = Vec::new();
    let mut add =
        |action_id: ActionId, name: Option<String>, regen: Regen, aura: Option<String>| {
            // A stat aura's bonus is a difference of two sums; less than this is their rounding.
            let (mp5, casting) = (regen.mp5.max(0.0), regen.casting.max(0.0));
            if mp5 < 1e-9 && casting < 1e-9 {
                return;
            }
            match sources
                .iter_mut()
                .find(|s| s.action_id == action_id && s.name == name && s.aura == aura)
            {
                Some(source) => {
                    source.mp5 += mp5;
                    source.casting += casting;
                }
                None => sources.push(ManaRegenSource {
                    action_id,
                    name,
                    mp5,
                    casting,
                    aura,
                }),
            }
        };
    for item in &env.sim.character(player).equipment {
        let regen = Regen {
            mp5: items::item_mp5(item),
            ..Regen::default()
        };
        add(ActionId::item(item.id), None, regen, None);
    }
    for (unit, id, regen) in &env.sim.regen_notes.flat {
        if *unit == player {
            add(named(id.clone()), None, *regen, None);
        }
    }
    let totem = |label: &str| {
        booked.iter().any(|source| match &source.aura {
            Some(aura) => aura == label,
            None => label == mp5_sources::PARTY_MANA_SPRING,
        })
    };
    let mut noted: Vec<&str> = Vec::new();
    for (id, regen) in &env.sim.regen_notes.auras {
        let aura = env.sim.aura(*id);
        if aura.unit != player || !aura.active || totem(&aura.label) {
            continue;
        }
        let name = aura.action_id.is_none().then(|| aura.label.clone());
        noted.push(&aura.label);
        let toggled = stat_auras.contains(&aura.label);
        add(
            named(aura.action_id.clone().unwrap_or_default()),
            name,
            *regen,
            toggled.then(|| aura.label.clone()),
        );
    }
    // The stat auras that are down at the pull: a trinket's or a set's MP5 proc.
    for label in stat_auras {
        if noted.contains(&label.as_str()) || totem(label) {
            continue;
        }
        let action_id = env
            .sim
            .get_aura(player, label)
            .and_then(|aura| env.sim.aura(aura).action_id.clone());
        if let (Some(action_id), Some(mp5)) = (action_id, mp5_sources::mp5_of(env, label)) {
            let regen = Regen {
                mp5,
                ..Regen::default()
            };
            add(named(action_id), None, regen, Some(label.clone()));
        }
    }
    sources
}
