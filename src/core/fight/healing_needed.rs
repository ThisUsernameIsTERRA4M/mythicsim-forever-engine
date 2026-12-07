//! The healing a player needs from others to live through a fight, for the application to show
//! beside a result (MythicSim Discord #feature-requests, 7 December 2026, WizardXeze: "the
//! healing per second needed to stay above zero for the whole fight").
//!
//! A fight has no healer, so its own health bar empties and stays empty. This reads the fight's
//! health events instead (every loss and every self heal, with their times) and asks of each
//! fight: with a steady stream of healing from the pull, what is the least healing per second
//! at which health never reaches zero? Health starts where the pull has it, healing and self
//! heals stop at the maximum, and a loss that takes health to nothing is a death.
//!
//! What it is not: a healer. The stream never overheals a hit that has not landed yet, never
//! reacts late and never runs out of mana, so the figure is a floor. The losses are the
//! simulation's: the prepared target's swings and what the player spends itself, with no boss
//! ability and no raid damage.
//!
//! Reading it changes nothing: events are copied as they happen and the search runs after the
//! fight's last event, on values of its own. `sim --rotation-stats` adds the result to the
//! player's metrics as `healingNeeded`; a player who loses no health has none.

use serde_json::{json, Value};

use crate::core::time::NS_PER_SECOND;

/// The layout of `healingNeeded`, raised when a field changes meaning.
pub(crate) const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// Health lost: a hit taken, or health the player spends.
    Loss,
    /// A self heal, which stops at the maximum.
    Gain,
    /// Health a cooldown lends with a higher maximum (Last Stand's gain).
    Lent,
    /// The lent health taken back, leaving at least 1 (Last Stand's expiry).
    TakenBack,
}

/// One health event of the fight being simulated.
#[derive(Clone, Copy, Debug)]
struct Event {
    /// Nanoseconds from the pull; an event before it counts at the pull.
    at: i64,
    kind: Kind,
    amount: f64,
    /// The maximum health once the event's own change to it is in.
    max_health: f64,
}

/// The fight's health events, and what the fights before it came to.
#[derive(Clone, Debug, Default)]
pub(crate) struct HealingNeeded {
    events: Vec<Event>,
    /// Health and maximum health at the pull of the fight being simulated.
    pull: Option<(f64, f64)>,
    /// The fights in which the player lost health, and for each the least steady healing per
    /// second it lives on: infinite when no stream saves it (one moment's losses take a full
    /// bar, [`MOST_BARS_PER_SECOND`]).
    needed: Vec<f64>,
    /// Over those fights, the health lost and the health self heals gave, each a second.
    lost_per_second: f64,
    self_healed_per_second: f64,
}

impl HealingNeeded {
    /// A new fight: nothing has happened to its health yet.
    pub(crate) fn begin(&mut self) {
        self.events.clear();
        self.pull = None;
    }

    /// The pull, with the health the player has and can have. What it lost or gained before
    /// the pull is in that health already, so the fight's events start here.
    pub(crate) fn at_pull(&mut self, health: f64, max_health: f64) {
        self.events.clear();
        self.pull = Some((health, max_health));
    }

    fn push(&mut self, at: i64, kind: Kind, amount: f64, max_health: f64) {
        if amount > 0.0 {
            self.events.push(Event {
                at: at.max(0),
                kind,
                amount,
                max_health,
            });
        }
    }

    pub(crate) fn loss(&mut self, at: i64, amount: f64, max_health: f64) {
        self.push(at, Kind::Loss, amount, max_health);
    }

    pub(crate) fn gain(&mut self, at: i64, amount: f64, max_health: f64) {
        self.push(at, Kind::Gain, amount, max_health);
    }

    /// The last gain was health a cooldown lends, not a heal.
    pub(crate) fn last_gain_is_lent(&mut self) {
        if let Some(event) = self.events.last_mut() {
            if event.kind == Kind::Gain {
                event.kind = Kind::Lent;
            }
        }
    }

    pub(crate) fn taken_back(&mut self, at: i64, amount: f64, max_health: f64) {
        self.push(at, Kind::TakenBack, amount, max_health);
    }

    /// The fight is over after `duration` nanoseconds: keep what it came to.
    pub(crate) fn end(&mut self, duration: i64) {
        let Some((health, max_health)) = self.pull else {
            return;
        };
        let seconds = duration as f64 / NS_PER_SECOND as f64;
        let total = |kind: Kind| -> f64 {
            self.events
                .iter()
                .filter(|event| event.kind == kind)
                .map(|event| event.amount)
                .sum()
        };
        let lost = total(Kind::Loss);
        if lost <= 0.0 || seconds <= 0.0 {
            return;
        }
        self.lost_per_second += lost / seconds;
        self.self_healed_per_second += total(Kind::Gain) / seconds;
        self.needed.push(least_healing(
            &self.events,
            health,
            max_health,
            lost / seconds,
        ));
    }

    /// `healingNeeded` as the application reads it, or nothing when the player lost no health
    /// in any fight. Every figure is healing or health a second.
    pub(crate) fn report(&self) -> Option<Value> {
        if self.needed.is_empty() {
            return None;
        }
        let fights = self.needed.len();
        let mut sorted: Vec<f64> = self.needed.clone();
        sorted.sort_by(f64::total_cmp);
        let survivable = sorted.iter().filter(|needed| needed.is_finite()).count();
        let mut out = json!({
            "version": VERSION,
            "fights": fights,
            "unsurvivable": fights - survivable,
            "damageTaken": rounded(self.lost_per_second / fights as f64),
            "selfHealing": rounded(self.self_healed_per_second / fights as f64),
        });
        // The healing that is enough in half of the fights, in 95 of 100 and in every one: the
        // value at that rank among the fights, left out when the fight at the rank cannot be
        // lived through at all.
        for (key, share) in [("median", 0.5), ("p95", 0.95), ("max", 1.0)] {
            let rank = ((fights as f64 * share).ceil() as usize).clamp(1, fights);
            let value = sorted[rank - 1];
            if value.is_finite() {
                out[key] = json!(rounded(value));
            }
        }
        Some(out)
    }
}

/// Whether the player lives through the events on `healing` a second: health starts at
/// `health`, the stream and the self heals stop at the maximum, and a loss that leaves nothing
/// is a death.
fn survives(events: &[Event], mut health: f64, mut max_health: f64, healing: f64) -> bool {
    let mut now = 0;
    for event in events {
        let waited = (event.at - now) as f64 / NS_PER_SECOND as f64;
        now = event.at;
        // The stream fills up to the maximum the wait had; health over it stays.
        if health < max_health {
            health = (health + healing * waited).min(max_health);
        }
        max_health = event.max_health;
        match event.kind {
            Kind::Loss => {
                health -= event.amount;
                if health <= 0.0 {
                    return false;
                }
            }
            Kind::Gain => health = (health + event.amount).min(max_health).max(health),
            Kind::Lent => health += event.amount,
            Kind::TakenBack => health -= event.amount.min(health - 1.0).max(0.0),
        }
    }
    true
}

/// Past this many health bars a second a fight counts as one no stream saves: the losses of one
/// moment take a full bar, and only refilling it within that moment would help.
const MOST_BARS_PER_SECOND: f64 = 10.0;

/// The least steady healing a second the player lives through the events on, to a thousandth,
/// or infinity when none up to [`MOST_BARS_PER_SECOND`] of the pull's maximum health is enough.
/// `lost_per_second` sizes the first guess.
fn least_healing(events: &[Event], health: f64, max_health: f64, lost_per_second: f64) -> f64 {
    if survives(events, health, max_health, 0.0) {
        return 0.0;
    }
    let most = (MOST_BARS_PER_SECOND * max_health).max(1.0);
    let mut low = 0.0;
    let mut high = lost_per_second.clamp(1.0, most);
    while !survives(events, health, max_health, high) {
        if high >= most {
            return f64::INFINITY;
        }
        low = high;
        high = (high * 2.0).min(most);
    }
    // Halving down to a ten-thousandth takes a few dozen steps; the count is a bound of its
    // own, so the search ends whatever the numbers are.
    for _ in 0..64 {
        if high - low <= 1e-4 {
            break;
        }
        let middle = 0.5 * (low + high);
        if survives(events, health, max_health, middle) {
            high = middle;
        } else {
            low = middle;
        }
    }
    high
}

/// A reported value to the third decimal.
fn rounded(value: f64) -> f64 {
    (value * 1e3).round() / 1e3
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: i64 = NS_PER_SECOND;

    fn loss(at: i64, amount: f64) -> Event {
        Event {
            at: at * SECOND,
            kind: Kind::Loss,
            amount,
            max_health: 1000.0,
        }
    }

    fn gain(at: i64, amount: f64) -> Event {
        Event {
            kind: Kind::Gain,
            ..loss(at, amount)
        }
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-3
    }

    /// A bar the losses never empty needs nothing.
    #[test]
    fn a_fight_the_bar_outlasts_needs_no_healing() {
        let events = [loss(2, 400.0), loss(4, 400.0)];
        assert_eq!(least_healing(&events, 1000.0, 1000.0, 200.0), 0.0);
    }

    /// Eleven hits of 600, 2 seconds apart, on a bar of 1,000. The stream is wasted before the
    /// first hit (the bar is full), which leaves 400. From there each hit moves health by
    /// 2h - 600, so after the eleventh it is 400 - 10 x (600 - 2h): above nothing only past
    /// 280 a second. The hits average 300.
    #[test]
    fn steady_hits_need_less_than_they_average_by_the_bar_they_spend() {
        let events: Vec<Event> = (1..=11).map(|n| loss(2 * n, 600.0)).collect();
        let needed = least_healing(&events, 1000.0, 1000.0, 300.0);
        assert!(near(needed, 280.0), "{needed}");
        assert!(!survives(&events, 1000.0, 1000.0, 279.9));
        assert!(survives(&events, 1000.0, 1000.0, 280.1));
    }

    /// The bar is spent over a short fight: three hits of 600 need (1,800 - 1,000) over the 4
    /// seconds between the first and the last, not the 300 a second the hits average.
    #[test]
    fn a_short_fight_spends_the_bar_first() {
        let events = [loss(2, 600.0), loss(4, 600.0), loss(6, 600.0)];
        let needed = least_healing(&events, 1000.0, 1000.0, 300.0);
        assert!(near(needed, 200.0), "{needed}");
    }

    /// A self heal counts for what fits under the maximum: one cast on a full bar is wasted,
    /// the same heal after a hit is not.
    #[test]
    fn a_self_heal_stops_at_the_maximum() {
        let wasted = [gain(1, 500.0), loss(2, 600.0), loss(4, 600.0)];
        let used = [loss(2, 600.0), gain(3, 500.0), loss(4, 600.0)];
        let without = [loss(2, 600.0), loss(4, 600.0)];
        let needs = |events: &[Event]| least_healing(events, 1000.0, 1000.0, 300.0);
        assert!(near(needs(&wasted), needs(&without)));
        assert!(near(needs(&without), 100.0), "{}", needs(&without));
        assert_eq!(needs(&used), 0.0);
    }

    /// Lent health raises the maximum while it lasts and is taken back without killing.
    #[test]
    fn lent_health_is_taken_back_and_never_kills() {
        let lend = Event {
            kind: Kind::Lent,
            amount: 300.0,
            max_health: 1300.0,
            ..loss(1, 300.0)
        };
        let back = Event {
            kind: Kind::TakenBack,
            ..loss(5, 300.0)
        };
        // 1,300 after the loan, a hit of 1,200 leaves 100, and the expiry takes 99 of it.
        let events = [lend, loss(2, 1200.0), back];
        assert!(survives(&events, 1000.0, 1000.0, 0.0));
        // Without the loan the same hit kills at any stream: the bar is full when it lands.
        assert!(least_healing(&[loss(2, 1200.0)], 1000.0, 1000.0, 600.0).is_infinite());
    }

    /// Two targets swing a millisecond apart and together take more than the bar: only
    /// refilling 200 health within that millisecond would save the player, 200,000 a second,
    /// which is no stream. The search ends and says so. (It once kept doubling until it could
    /// no longer narrow.)
    #[test]
    fn losses_a_moment_apart_that_take_the_bar_cannot_be_survived() {
        let just_after = |seconds: i64, amount: f64| Event {
            at: seconds * SECOND + 1_000_000,
            ..loss(seconds, amount)
        };
        let events = [loss(2, 600.0), just_after(2, 600.0)];
        assert!(least_healing(&events, 1000.0, 1000.0, 600.0).is_infinite());
        // The same pair on a bar they leave 100 of needs nothing, and a third hit of 500 two
        // seconds on needs the 400 it is short by over those 2.001 seconds.
        let events = [loss(2, 450.0), just_after(2, 450.0)];
        assert_eq!(least_healing(&events, 1000.0, 1000.0, 450.0), 0.0);
        let events = [loss(2, 450.0), just_after(2, 450.0), just_after(4, 500.0)];
        let needed = least_healing(&events, 1000.0, 1000.0, 700.0);
        assert!(near(needed, 400.0 / 2.001), "{needed}");
    }

    /// The report ranks the fights: the median, the 95th of 100 and the worst, with the
    /// averages a second, and leaves a rank out when its fight cannot be lived through.
    #[test]
    fn the_report_ranks_the_fights() {
        let mut needed = HealingNeeded::default();
        assert!(needed.report().is_none());
        for fight in 0..100 {
            needed.begin();
            needed.at_pull(1000.0, 1000.0);
            // Three hits 2 seconds apart, a little harder each fight; the last fight's first
            // hit takes the whole bar.
            let hit = if fight == 99 {
                1000.0
            } else {
                600.0 + f64::from(fight)
            };
            // Events come in the fight's order: the self heal lands between the first two hits.
            needed.loss(2 * SECOND, hit, 1000.0);
            needed.gain(3 * SECOND, 10.0, 1000.0);
            needed.loss(4 * SECOND, hit, 1000.0);
            needed.loss(6 * SECOND, hit, 1000.0);
            needed.end(10 * SECOND);
        }
        let out = needed.report().expect("a report");
        assert_eq!(out["version"], VERSION);
        assert_eq!(out["fights"], 100);
        assert_eq!(out["unsurvivable"], 1);
        assert_eq!(out["selfHealing"], 1.0);
        // Fight n needs (3 x (600 + n) - 10 - 1,000) / 4: the 50th is n = 49, the 95th n = 94.
        let median = out["median"].as_f64().unwrap();
        let p95 = out["p95"].as_f64().unwrap();
        assert!(near(median, (3.0 * 649.0 - 1010.0) / 4.0), "{median}");
        assert!(near(p95, (3.0 * 694.0 - 1010.0) / 4.0), "{p95}");
        assert!(out.get("max").is_none(), "the worst fight has no answer");
    }

    /// Health spent before the pull is in the pull's health, not an event of the fight.
    #[test]
    fn what_happens_before_the_pull_is_in_its_health() {
        let mut needed = HealingNeeded::default();
        needed.begin();
        needed.loss(-10 * SECOND, 300.0, 1000.0);
        needed.at_pull(700.0, 1000.0);
        needed.loss(2 * SECOND, 600.0, 1000.0);
        needed.end(10 * SECOND);
        // 700 at the pull, 600 lost once: 60 a second over 10 seconds, and no healing needed.
        let out = needed.report().expect("a report");
        assert_eq!(out["damageTaken"], 60.0);
        assert_eq!(out["median"], 0.0);
    }

    /// A fight without a loss is not counted, and a player who never loses health has no
    /// report.
    #[test]
    fn fights_without_losses_are_left_out() {
        let mut needed = HealingNeeded::default();
        needed.begin();
        needed.at_pull(1000.0, 1000.0);
        needed.gain(SECOND, 50.0, 1000.0);
        needed.end(10 * SECOND);
        assert!(needed.report().is_none());
    }
}
