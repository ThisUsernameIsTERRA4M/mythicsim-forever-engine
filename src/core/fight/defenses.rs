//! What a player the target swings at takes those swings with, for the application to show
//! beside a result (MythicSim Discord #feature-requests, 7 December 2026, WizardXeze): its
//! health at the pull, and the table the target's swing rolls on, at the pull and over the
//! fight.
//!
//! Nothing here is computed apart from the fight. The table is read off the prepared rolls
//! each swing uses (`enemy::swing_rolls`), the same row the swing's own roll reads, so a stat
//! aura that changes them (Shield Block, Holy Shield, a trinket) shows as it acts. The health
//! is the fight's own maximum at 0:00, after the pre-pull actions, so a form and every buff
//! that is up at the pull are in it.
//!
//! Reading it changes nothing: the tally counts and adds, draws no random number and feeds
//! nothing back into the fight. `sim --rotation-stats` adds it to the player's metrics as
//! `defenses`; a fight in which no target swings at the player has none.

use serde_json::{json, Value};

use crate::contracts::prepared_v2::EnemyRolls;

use super::{enemy::swing_rolls, Agent, Fight};

/// The layout of `defenses`, raised when a field changes meaning.
pub(crate) const VERSION: u32 = 1;

/// One roll of the target's swing, as the shares of it each outcome gets.
///
/// Go `outcomeEnemyMeleeWhite` reads one roll in [0, 1) against the running sum of the steps,
/// in this order, so a step gets what the steps before it leave of the roll: with miss, dodge,
/// parry and block at 100% together the roll never reaches a crit or a crushing blow, which is
/// what pushing them off the table means. The shares add up to one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Table {
    pub miss: f64,
    pub dodge: f64,
    pub parry: f64,
    pub block: f64,
    pub crit: f64,
    pub crush: f64,
    pub hit: f64,
}

impl Table {
    /// The shares of one roll on these rolls.
    pub(crate) fn of(rolls: &EnemyRolls) -> Table {
        let (mut sum, mut before) = (0.0_f64, 0.0_f64);
        let mut step = |chance: f64| {
            sum += chance;
            let reached = sum.clamp(0.0, 1.0);
            let share = reached - before;
            before = reached;
            share
        };
        let miss = step(rolls.miss_chance);
        let dodge = step(rolls.dodge_chance);
        let parry = step(rolls.parry_chance);
        let block = step(rolls.block_chance);
        let crit = step(rolls.crit_chance);
        let crush = step(rolls.crush_chance);
        Table {
            miss,
            dodge,
            parry,
            block,
            crit,
            crush,
            hit: 1.0 - before,
        }
    }

    fn add(&mut self, other: &Table) {
        self.miss += other.miss;
        self.dodge += other.dodge;
        self.parry += other.parry;
        self.block += other.block;
        self.crit += other.crit;
        self.crush += other.crush;
        self.hit += other.hit;
    }

    fn json(&self, scale: f64) -> serde_json::Map<String, Value> {
        let mut out = serde_json::Map::new();
        for (key, value) in [
            ("miss", self.miss),
            ("dodge", self.dodge),
            ("parry", self.parry),
            ("block", self.block),
            ("crit", self.crit),
            ("crush", self.crush),
            ("hit", self.hit),
        ] {
            out.insert(key.into(), json!(rounded(value * scale)));
        }
        out
    }
}

/// How far the steps ahead of the crushing blow are past filling the roll: miss, dodge, parry,
/// block and crit together, less one. At nothing or above, no roll reaches a crushing blow and
/// this is what there is to spare; below, it is the part of the roll still open to one (and to
/// a plain hit).
pub(crate) fn crush_margin(rolls: &EnemyRolls) -> f64 {
    rolls.miss_chance
        + rolls.dodge_chance
        + rolls.parry_chance
        + rolls.block_chance
        + rolls.crit_chance
        - 1.0
}

/// The player's defenses at the first fight's pull.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pull {
    health: f64,
    table: Table,
    /// The crushing blow's own chance, before the steps ahead of it take their share: nothing
    /// for a target that lands none.
    crush_chance: f64,
    crush_margin: f64,
}

/// The tally of a fight's defenses over every iteration.
#[derive(Clone, Debug, Default)]
pub(crate) struct Defenses {
    pull: Option<Pull>,
    /// The target swings rolled, and each outcome's shares of them added up.
    swings: u64,
    sum: Table,
    /// The swings rolled on a table with no crit, and with no crushing blow.
    crit_free: u64,
    crush_free: u64,
}

impl Defenses {
    /// A target's swing rolled on `rolls`.
    #[inline]
    pub(crate) fn swing(&mut self, rolls: &EnemyRolls) {
        let table = Table::of(rolls);
        self.swings += 1;
        self.sum.add(&table);
        if table.crit <= 0.0 {
            self.crit_free += 1;
        }
        if table.crush <= 0.0 {
            self.crush_free += 1;
        }
    }

    /// `defenses` as the application reads it, or nothing when no target swings at the player.
    /// Every chance is a share of one roll, from 0 to 1.
    pub(crate) fn report(&self, target_level: i32) -> Option<Value> {
        let pull = self.pull?;
        let mut at_pull = pull.table.json(1.0);
        at_pull.insert("crushChance".into(), json!(rounded(pull.crush_chance)));
        at_pull.insert("crushMargin".into(), json!(rounded(pull.crush_margin)));
        let mut out = json!({
            "version": VERSION,
            "targetLevel": target_level,
            "health": rounded(pull.health),
            "pull": at_pull,
            "swings": self.swings,
        });
        if self.swings > 0 {
            let swings = self.swings as f64;
            let mut fight = self.sum.json(1.0 / swings);
            fight.insert(
                "critFree".into(),
                json!(rounded(self.crit_free as f64 / swings)),
            );
            fight.insert(
                "crushFree".into(),
                json!(rounded(self.crush_free as f64 / swings)),
            );
            out["fight"] = Value::Object(fight);
        }
        Some(out)
    }
}

/// A reported value to the sixth decimal: the sums behind it carry float noise the reader has
/// no use for, and nothing reads as plain zero.
fn rounded(value: f64) -> f64 {
    let rounded = (value * 1e6).round() / 1e6;
    if rounded == 0.0 {
        0.0
    } else {
        rounded
    }
}

impl<A: Agent> Fight<A> {
    /// Read the player's defenses as the first fight's pull has them: the maximum health with
    /// the stat auras that are up, and the row the first target's swing would roll on now.
    /// Every copy of the target exports the same rolls, so the first stands for all of them.
    pub(crate) fn read_defenses_at_pull(&mut self) {
        if self.defenses.pull.is_some() {
            return;
        }
        let Some(enemy) = self.enemies.first() else {
            return;
        };
        let rolls = swing_rolls(&enemy.values, self.player.reduced_avoidance, self.stat_mask);
        let pull = Pull {
            health: self.player_max_health(),
            table: Table::of(rolls),
            crush_chance: rolls.crush_chance,
            crush_margin: crush_margin(rolls),
        };
        self.defenses.pull = Some(pull);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rolls(chances: [f64; 6]) -> EnemyRolls {
        let [miss, dodge, parry, block, crit, crush] = chances;
        EnemyRolls {
            armor_multiplier: 1.0,
            bonus_damage_taken: 0.0,
            target_multiplier: 1.0,
            miss_chance: miss,
            dodge_chance: dodge,
            parry_chance: parry,
            block_chance: block,
            crit_chance: crit,
            crush_chance: crush,
            block_reduction: 0.0,
            block_value: None,
            block_value_multiplier: None,
            school_damage_taken_multiplier: None,
            table_damage_taken_multiplier: None,
        }
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-12
    }

    /// With room on the roll every step has its own chance and a plain hit takes the rest.
    #[test]
    fn a_table_with_room_gives_every_step_its_chance() {
        let rolls = rolls([0.05, 0.10, 0.08, 0.20, 0.02, 0.15]);
        let table = Table::of(&rolls);
        for (got, want) in [
            (table.miss, 0.05),
            (table.dodge, 0.10),
            (table.parry, 0.08),
            (table.block, 0.20),
            (table.crit, 0.02),
            (table.crush, 0.15),
            (table.hit, 0.40),
        ] {
            assert!(near(got, want), "{got} for {want}");
        }
        assert!(near(crush_margin(&rolls), -0.55));
    }

    /// Shield Block's 75% on top: the steps ahead fill the roll, so a crit keeps only what
    /// they leave and no roll reaches a crushing blow or a plain hit.
    #[test]
    fn a_full_table_pushes_the_crush_off_and_cuts_the_crit() {
        let rolls = rolls([0.05, 0.10, 0.08, 0.76, 0.02, 0.15]);
        let table = Table::of(&rolls);
        assert!(near(table.block, 0.76));
        assert!(near(table.crit, 0.01), "{}", table.crit);
        assert_eq!(table.crush, 0.0);
        assert_eq!(table.hit, 0.0);
        assert!(near(crush_margin(&rolls), 0.01));

        // Past 100% before the crit, it is off the table too, and block has what was left.
        let rolls = self::rolls([0.05, 0.10, 0.08, 0.95, 0.02, 0.15]);
        let table = Table::of(&rolls);
        assert!(near(table.block, 0.77), "{}", table.block);
        assert_eq!(table.crit, 0.0);
        assert_eq!(table.crush, 0.0);
        let total = table.miss
            + table.dodge
            + table.parry
            + table.block
            + table.crit
            + table.crush
            + table.hit;
        assert!(near(total, 1.0));
    }

    /// The fight's shares are the mean over the swings, and a swing counts as free of a crit
    /// or a crushing blow only when its own table has none.
    #[test]
    fn the_tally_averages_the_swings_tables() {
        let open = rolls([0.05, 0.10, 0.05, 0.30, 0.0, 0.15]);
        let shut = rolls([0.05, 0.10, 0.05, 1.05, 0.0, 0.15]);
        let mut defenses = Defenses::default();
        assert!(defenses.report(63).is_none(), "no pull, no report");
        defenses.pull = Some(Pull {
            health: 8000.0,
            table: Table::of(&open),
            crush_chance: open.crush_chance,
            crush_margin: crush_margin(&open),
        });
        defenses.swing(&open);
        for _ in 0..3 {
            defenses.swing(&shut);
        }
        let out = defenses.report(63).expect("a report");
        assert_eq!(out["version"], VERSION);
        assert_eq!(out["targetLevel"], 63);
        assert_eq!(out["health"], 8000.0);
        assert_eq!(out["swings"], 4);
        assert_eq!(out["pull"]["block"], 0.3);
        assert_eq!(out["pull"]["crush"], 0.15);
        assert_eq!(out["pull"]["crushChance"], 0.15);
        assert_eq!(out["pull"]["crushMargin"], -0.5);
        assert_eq!(out["pull"]["hit"], 0.35);
        // One swing in four can be crushed: 15% of a quarter of the swings.
        assert_eq!(out["fight"]["crush"], 0.0375);
        assert_eq!(out["fight"]["crushFree"], 0.75);
        assert_eq!(out["fight"]["critFree"], 1.0);
        assert_eq!(out["fight"]["block"], 0.675);
    }

    #[test]
    fn values_are_rounded_and_zero_is_plain() {
        assert_eq!(rounded(0.1 + 0.2), 0.3);
        assert!(rounded(-0.000_000_01).is_sign_positive());
    }
}
