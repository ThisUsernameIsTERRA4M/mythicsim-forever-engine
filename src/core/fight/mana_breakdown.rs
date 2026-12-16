//! What gave the mana in each of the player's mana rows, for the results only
//! (docs/prepared-v2.md): the abilities whose hits, crits or casts triggered a proc such as
//! Judgement of Wisdom, and the items, buffs, oils and talents behind the regeneration rows.
//! It tallies mana already gained: no random number is drawn and nothing simulated reads it.

use std::collections::BTreeMap;

use super::{metrics::ActionIdReport, Agent, Fight, Side, SpellId};
use crate::contracts::prepared_v2::{ActionId, ManaRegenSource};

/// The regeneration's Spirit, beside the engine's tags 1 (casting) and 2 (not casting).
const SPIRIT_TAG: i32 = 3;

/// Evocation, the one aura outside Innervate (which has a row of its own) that lets all of the
/// Spirit regeneration continue while casting.
const EVOCATION: i32 = 12051;

/// What a part of a row's mana came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    /// The ability that triggered it.
    Trigger(SpellId),
    /// A regeneration source, by its place in [`ManaBreakdown::sources`].
    Regen(usize),
    /// Spirit, out of casting.
    Spirit,
    Evocation,
}

#[derive(Clone, Copy, Debug, Default)]
struct Gained {
    events: u64,
    gain: f64,
    actual: f64,
}

impl Gained {
    fn add(&mut self, gain: f64, actual: f64) {
        self.events += 1;
        self.gain += gain;
        self.actual += actual;
    }
}

#[derive(Clone, Debug)]
struct RegenSource {
    id: ActionId,
    name: Option<String>,
    mp5: f64,
    casting: f64,
    /// The source's stat aura's place in `Fight::stat_mask`; none for one that never goes down.
    place: Option<(u32, u32)>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ManaBreakdown {
    sources: Vec<RegenSource>,
    /// Over every fight, by resource metrics and part.
    gained: BTreeMap<(usize, Part), Gained>,
    /// One tick's mana by part, kept to spare an allocation a tick.
    tick: Vec<(Part, f64)>,
}

impl<A: Agent> Fight<A> {
    /// Credits mana `side` gained to the player's spell whose hit the listeners are seeing, if
    /// one is.
    pub(crate) fn credit_mana_trigger(
        &mut self,
        side: Side,
        metrics: usize,
        gain: f64,
        actual: f64,
    ) {
        let Some(trigger) = self.hit_source.filter(|_| side == Side::Player) else {
            return;
        };
        if self.spells[trigger].caster == Side::Player {
            self.mana_breakdown
                .gained
                .entry((metrics, Part::Trigger(trigger)))
                .or_default()
                .add(gain, actual);
        }
    }

    pub(crate) fn bind_mana_regen_sources(
        &mut self,
        exported: &[ManaRegenSource],
        places: &[(u32, u32)],
    ) -> Result<(), String> {
        for source in exported {
            let place = self.source_place(source.aura.as_deref(), places)?;
            self.mana_breakdown.sources.push(RegenSource {
                id: source.action_id.clone(),
                name: source.name.clone(),
                mp5: source.mp5,
                casting: source.casting,
                place,
            });
        }
        Ok(())
    }

    /// Splits what a player's mana tick left in the regeneration row `metrics` between its
    /// sources. Each gets the mana its MP5 and its share of Spirit regeneration make, and loses
    /// the same share of it to a full bar as the row did.
    pub(crate) fn split_mana_tick(
        &mut self,
        gain: f64,
        actual: f64,
        casting: bool,
        metrics: usize,
    ) {
        if gain <= 0.0 {
            return;
        }
        let per_second = self.player.mana_regen_multiplier * 2.0;
        // Innervate's own part has left the row already: what stays is the regeneration without it.
        let (multiplier, full) = match self.player.spirit_attribution {
            Some(innervate) => (innervate.multiplier, innervate.force_full),
            None => (
                self.player.spirit_regen_multiplier,
                self.player.force_full_spirit_regen,
            ),
        };
        let all_spirit = self.player.powers.spirit_regen_per_second * multiplier;
        // Evocation multiplies the Spirit regeneration too, so the sources keep the plain rate.
        let spirit = if full {
            all_spirit.min(self.player.powers.spirit_regen_per_second)
        } else {
            all_spirit
        };
        let mut tick = std::mem::take(&mut self.mana_breakdown.tick);
        tick.clear();
        for (index, source) in self.mana_breakdown.sources.iter().enumerate() {
            if !self.source_place_up(source.place) {
                continue;
            }
            let spirit = if casting {
                spirit * source.casting
            } else {
                0.0
            };
            let mana = (source.mp5 / 5.0 + spirit) * per_second;
            if mana > 0.0 {
                tick.push((Part::Regen(index), mana));
            }
        }
        if !casting && spirit * per_second > 0.0 {
            tick.push((Part::Spirit, spirit * per_second));
        }
        if full {
            let continued = if casting {
                self.player.spirit_regen_rate_casting.min(1.0)
            } else {
                1.0
            };
            let mana = (all_spirit - spirit * continued) * per_second;
            if mana > 0.0 {
                tick.push((Part::Evocation, mana));
            }
        }
        // An item swap or a debuff can leave the row less than its sources give at the pull.
        let total: f64 = tick.iter().map(|(_, mana)| mana).sum();
        let scale = if total > gain { gain / total } else { 1.0 };
        let landed = (actual / gain).clamp(0.0, 1.0);
        for &(part, mana) in &tick {
            let mana = mana * scale;
            self.mana_breakdown
                .gained
                .entry((metrics, part))
                .or_default()
                .add(mana, mana * landed);
        }
        self.mana_breakdown.tick = tick;
    }

    /// Each mana row's `source` ID with its `parts`, summed over every fight. A row with nothing
    /// to list is left out; what a row gained beyond its parts has no known source.
    pub(crate) fn mana_breakdown_report(&self) -> Vec<serde_json::Value> {
        let spirit = ActionId {
            other_id: "OtherActionManaRegen".into(),
            tag: SPIRIT_TAG,
            ..ActionId::default()
        };
        let evocation = ActionId::spell(EVOCATION);
        let mut rows: BTreeMap<&ActionId, BTreeMap<(&ActionId, Option<&str>), Gained>> =
            BTreeMap::new();
        for (&(metrics, part), gained) in &self.mana_breakdown.gained {
            let id = match part {
                Part::Trigger(spell) => (&self.spells[spell].id, None),
                Part::Regen(index) => {
                    let source = &self.mana_breakdown.sources[index];
                    (&source.id, source.name.as_deref())
                }
                Part::Spirit => (&spirit, None),
                Part::Evocation => (&evocation, None),
            };
            let total = rows
                .entry(&self.resources[metrics].id)
                .or_default()
                .entry(id)
                .or_default();
            total.events += gained.events;
            total.gain += gained.gain;
            total.actual += gained.actual;
        }
        rows.into_iter()
            .map(|(source, parts)| {
                let parts: Vec<_> = parts
                    .into_iter()
                    .map(|((id, name), gained)| {
                        let mut part = serde_json::json!({
                            "id": ActionIdReport::from(id),
                            "events": gained.events,
                            "gain": gained.gain,
                            "actualGain": gained.actual,
                        });
                        if let Some(name) = name {
                            part["name"] = name.into();
                        }
                        part
                    })
                    .collect();
                serde_json::json!({ "source": ActionIdReport::from(source), "parts": parts })
            })
            .collect()
    }
}
