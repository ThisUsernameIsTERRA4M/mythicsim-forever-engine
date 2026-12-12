//! Prayer of Mending in MythicSim's healer sims under Forever's rules: the buff goes on the tank
//! and waits there until the tank is hit. Then a charge heals, and the buff moves to another
//! member of the party with a charge less and its duration again (30 seconds a player, as the
//! tooltip states). It ends when the charges run out, when it waits a whole duration on a player
//! nobody hits, or when a new cast replaces it.
//!
//! On Onyxia, rank 3 samples measured waits for damage or a direct heal.
//! In other encounters, who is hit and when comes from the party's damage (`prepare::party_damage`): each member's
//! hits arrive at random at its rate, so the wait for the next one is drawn afresh each time.
//! Under the Go reference's rules the heal book heals all five charges at once instead.

use crate::core::{
    fight::{heals::HealBook, Fight, PRIORITY_LOW},
    queue::Handle,
};

use super::super::agent::PriestAgent;

/// The class action that runs a charge.
pub(crate) const MENDING_TAG: u32 = 1;

/// The tank, where a cast puts the buff.
const TANK: usize = 0;

/// The buff running on the party.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MendingRun {
    rank: usize,
    charges: u32,
    duration: i64,
    holder: usize,
    onyxia_triggers: bool,
    /// The next charge's heal, when the holder is hit before the buff runs out.
    hop: Option<Handle>,
}

/// A cast of rank `rank`: the buff replaces the one running and goes on the tank.
pub(crate) fn cast(
    fight: &mut Fight<PriestAgent>,
    book: &HealBook,
    rank: usize,
    charges: u32,
    duration: i64,
    onyxia_triggers: bool,
) {
    if let Some(hop) = fight.agent.mending.take().and_then(|run| run.hop) {
        fight.queue.cancel(hop);
    }
    let run = MendingRun {
        rank,
        charges,
        duration,
        holder: TANK,
        onyxia_triggers,
        hop: None,
    };
    wait(fight, book, run);
}

/// The holder is hit: a charge heals and the buff moves on with what is left.
pub(crate) fn hop(fight: &mut Fight<PriestAgent>, book: &HealBook) {
    let Some(mut run) = fight.agent.mending.take() else {
        return;
    };
    book.mending_heal(fight, run.rank);
    run.charges -= 1;
    if run.charges == 0 {
        return;
    }
    run.holder = book.next_holder(fight, run.holder);
    wait(fight, book, run);
}

/// Waits on the holder for its next hit, when that comes within the buff's duration.
fn wait(fight: &mut Fight<PriestAgent>, book: &HealBook, mut run: MendingRun) {
    let wait = if run.onyxia_triggers {
        let Some(wait) = onyxia_wait(run.holder, fight.random("Party Hit")) else {
            return;
        };
        wait
    } else {
        book.mending_wait(fight, run.holder)
    };
    if wait > run.duration {
        return;
    }
    let at = fight.now + wait;
    run.hop = Some(fight.schedule_class_action(at, PRIORITY_LOW, MENDING_TAG));
    fight.agent.mending = Some(run);
}

/// Probability of damage or a non-periodic heal within each successive second on Onyxia.
/// At each second the table uses the median of seven raids, weighting players equally within each role.
const TANK_TRIGGER_CDF: [f64; 30] = [
    0.396652, 0.57337, 0.654232, 0.715769, 0.764212, 0.798968, 0.825911, 0.848082, 0.865388,
    0.876268, 0.887353, 0.896504, 0.904595, 0.911658, 0.918415, 0.923583, 0.927969, 0.932355,
    0.93646, 0.940407, 0.944354, 0.948054, 0.951125, 0.954195, 0.957265, 0.959865, 0.96189,
    0.965178, 0.969856, 0.974535,
];
const RAID_TRIGGER_CDF: [f64; 30] = [
    0.190911, 0.293715, 0.355407, 0.394882, 0.425812, 0.451931, 0.474349, 0.49463, 0.512212,
    0.527712, 0.541557, 0.553708, 0.564679, 0.5746, 0.58372, 0.592167, 0.600112, 0.607485,
    0.614397, 0.621118, 0.627515, 0.633801, 0.639709, 0.645293, 0.650754, 0.656155, 0.661399,
    0.665864, 0.670143, 0.674135,
];

/// Sample the residual time to an incoming event. A roll beyond the last bin expires.
fn onyxia_wait(holder: usize, roll: f64) -> Option<i64> {
    let cdf = if holder == TANK {
        &TANK_TRIGGER_CDF
    } else {
        &RAID_TRIGGER_CDF
    };
    let bin = cdf.partition_point(|&p| p <= roll);
    let upper = cdf.get(bin)?;
    let lower = if bin == 0 { 0.0 } else { cdf[bin - 1] };
    let seconds = bin as f64 + (roll - lower) / (upper - lower);
    Some((seconds * crate::core::time::NS_PER_SECOND as f64) as i64)
}
