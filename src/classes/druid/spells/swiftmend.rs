//! Swiftmend (18562) heals for the full duration of the Druid's active Rejuvenation or
//! Regrowth, with the healing crit roll. Under Forever's rules the periodic heal keeps ticking.
//! Forever uses the larger full-duration heal when both are active.

use crate::core::fight::{heals::HealBook, Fight, SpellId};

use super::super::{agent::DruidAgent, prepare::heals};

/// The eligible periodic heals, in the order used by the reference.
pub(crate) const PERIODIC_HEALS: [&[i32]; 2] = [heals::REJUVENATION, heals::REGROWTH];

/// Copy the full periodic healing snapshotted by the chosen spell.
pub(crate) fn cast(
    fight: &mut Fight<DruidAgent>,
    book: &HealBook,
    ranks: &[usize],
    spell: SpellId,
) {
    // Wild Growth counts for Idol of Synthesis but cannot supply the copied heal.
    if let Some(rank) = book.rank_of(spell) {
        book.cut_cooldown(
            fight,
            rank,
            &[heals::REJUVENATION, heals::REGROWTH, heals::WILD_GROWTH],
        );
    }
    let selected = {
        let mut active = book.active_hots(fight, ranks);
        if fight.agent.swiftmend_preserves_hot {
            active.max_by(|(_, a), (_, b)| a.total_cmp(b))
        } else {
            active.next()
        }
    };
    let Some((dot, amount)) = selected else {
        return;
    };
    if !fight.agent.swiftmend_preserves_hot {
        let aura = fight.dots[dot].aura;
        fight.deactivate_aura(aura);
    }
    book.heal_for(fight, spell, amount);
}
