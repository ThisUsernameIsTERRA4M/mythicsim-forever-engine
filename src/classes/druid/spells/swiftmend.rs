//! Swiftmend (18562) heals for the full duration of the Druid's active Rejuvenation or
//! Regrowth, with the healing crit roll. Under Forever's rules the periodic heal keeps ticking.
//! Rejuvenation goes first, then Regrowth, the highest rank of each first.

use crate::core::fight::{heals::HealBook, Fight, SpellId};

use super::super::{agent::DruidAgent, prepare::heals};

/// The heals over time Swiftmend can use, in the order it looks for them.
pub(crate) const PERIODIC_HEALS: [&[i32]; 2] = [heals::REJUVENATION, heals::REGROWTH];

/// Heal for the first eligible periodic effect's full amount.
pub(crate) fn cast(
    fight: &mut Fight<DruidAgent>,
    book: &HealBook,
    ranks: &[usize],
    spell: SpellId,
) {
    // Idol of Synthesis counts the heals over time up when Swiftmend lands.
    if let Some(rank) = book.rank_of(spell) {
        book.cut_cooldown(fight, rank);
    }
    let Some((dot, amount)) = book.hot_up(fight, ranks) else {
        return;
    };
    if !fight.agent.swiftmend_preserves_hot {
        let aura = fight.dots[dot].aura;
        fight.deactivate_aura(aura);
    }
    book.heal_for(fight, spell, amount);
}
