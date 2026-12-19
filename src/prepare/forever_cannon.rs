//! Cannonball Runner (13382) under Forever's rules: "Use: Summons a Scarlet Cannon that fires at
//! targets, dealing 85 to 139 Holy damage. This effect deals 2 times as much damage to Undead
//! enemies." (Spell 6251, client 1.60.1.71542).
//!
//! The rows (wago.tools `product=wowf`, build 1.60.1.71542):
//! - Spell 6251, Summon Scarlet Cannon: SpellEffect 683398 summons creature 11199 (Misc 11199,
//!   SummonProperties 6792) for the row's 10000 ms; SpellEffect 1351920, a dummy with base points
//!   2, is the description's `$s2`, the multiplier against Undead.
//! - Spell 17501, Cannon Fire: a 1000 ms cast (CastTimes 4), SpellEffect 695041 School Damage of
//!   112 with Variance 0.48 (85.12 to 138.88) Holy, on enemies within 5 yd of the destination
//!   (implicit target 16, radius 5), missile speed 25.
//! - The live item row: a 300000 ms cooldown and 10000 ms on category 1141, the trinkets'.
//!
//! No row says how often the cannon fires, how often it crits or whether it can miss: that is the
//! creature's AI and level. Forever's combat logs say it (431 cannons in 379 forever.warcraftlogs.com
//! dungeon and raid reports, read 19 December 2026; numbers in `docs/mechanics.md`): the cannon
//! begins its first Cannon Fire 0.4 sec after it is summoned on average and chain casts it, each
//! cast beginning 0.615 sec after the last one ends, so six land in its 10 sec. None of 28,088
//! hits missed or was partly resisted, Onyxia's included. It crits 3.6% of the time against
//! bosses (168 of 4,684) and 6.4% against other creatures, for twice the damage; a sim fights a
//! boss, so it takes the boss rate. The hit scales with neither the owner's spell power nor the
//! owner's damage bonuses, only with what the target takes.
//!
//! The cannon is a guardian the trinket's use summons, as Dragon's Call summons its whelp
//! (`classic_whelp.rs`): the pet is added when the trinket is worn, disabled until the use, and
//! the exporter describes it with the use (`scarlet_cannon`).

use std::rc::Rc;

use serde_json::{json, Value};

use crate::contracts::prepared_v2::ActionId;

use super::character::constants::SPELL_CRIT_RATING_PER_CRIT_PERCENT;
use super::character::{cooldown_type, MajorCooldown};
use super::env::Environment;
use super::items::slot;
use super::pet::PetConfig;
use super::sim::{Sim, UnitId, MILLISECOND};
use super::spell::{school, Cast, CastConfig, DefenseType, ProcMask, SpellConfig, SpellFlag};
use super::spelldata::must_find;
use super::stats::{Stat, Stats};

/// Cannonball Runner.
pub(crate) const CANNONBALL_RUNNER: i32 = 13382;

/// Its use, Summon Scarlet Cannon.
pub(crate) const SUMMON_SCARLET_CANNON: i32 = 6251;

/// The cannon's spell.
pub(crate) const CANNON_FIRE: i32 = 17501;

/// The summoned guardian's name, which the exporter recognizes as a guardian an effect summons.
pub(crate) const CANNON_NAME: &str = "Scarlet Cannon";

/// The creature types the cannon deals more to, and the multiplier: Spell 6251's `$s2`
/// (SpellEffect 1351920, base points 2), "2 times as much damage to Undead enemies".
pub(crate) const CANNON_VERSUS: &[&str] = &["MobTypeUndead"];

/// Measured from the logs (see the module documentation): from the summon to the first Cannon
/// Fire's cast beginning, the mean of 1,203 summons (median 0.39 sec).
pub(crate) const FIRST_CAST_DELAY_MS: i64 = 400;

/// Measured from the logs: from the end of one Cannon Fire's cast to the next cast beginning, the
/// mean of 13,114 (median 0.617 sec).
pub(crate) const RECAST_DELAY_MS: i64 = 615;

/// Measured from the logs: the cannon's chance to crit a boss, in percent (168 of 4,684 hits).
pub(crate) const CANNON_CRIT_PERCENT: f64 = 3.6;

/// Whether the player wears Cannonball Runner under Forever's rules.
fn wears_cannonball_runner(sim: &Sim, player: UnitId) -> bool {
    sim.rules == super::sim::Rules::Forever
        && [slot::TRINKET1, slot::TRINKET2]
            .into_iter()
            .any(|trinket| sim.character(player).equipment[trinket].id == CANNONBALL_RUNNER)
}

/// A gear pet constructor, as Go's `RegisterGearPetConstructor`: a worn Cannonball Runner gets
/// its cannon, disabled until the use summons it.
pub(crate) fn construct_gear_pets(sim: &mut Sim, player: UnitId) {
    if !wears_cannonball_runner(sim, player) {
        return;
    }
    let mut base_stats = Stats::default();
    base_stats[Stat::Health] = 1000.0;
    // A simulated pet has a mana bar; Cannon Fire costs none of it.
    base_stats[Stat::Mana] = 100.0;
    base_stats[Stat::SpellCritRating] = CANNON_CRIT_PERCENT * SPELL_CRIT_RATING_PER_CRIT_PERCENT;
    let cannon = sim.new_pet(PetConfig {
        name: CANNON_NAME.to_string(),
        owner: player,
        base_stats,
        // The cannon is no pet of the owner's: it takes none of the owner's stats.
        stat_inheritance: Rc::new(|_, _| Stats::default()),
        enabled_on_start: false,
        is_guardian: true,
        is_dynamic: false,
        has_dynamic_melee_speed_inheritance: false,
        has_dynamic_cast_speed_inheritance: false,
        has_resource_regen_inheritance: false,
        starts_at_owner_distance: false,
    });
    sim.unit_mut(cannon).level = sim.unit(player).level;
    sim.enable_pet_mana_bar(cannon);
    sim.pet_data_mut(cannon).on_initialize = Some(Rc::new(initialize));
    sim.add_pet(player, cannon);
}

/// Whether the player has the cannon.
pub(crate) fn cannon_of(sim: &Sim, player: UnitId) -> Option<UnitId> {
    sim.unit(player)
        .pets
        .iter()
        .copied()
        .find(|pet| sim.pet_data(*pet).name == CANNON_NAME)
}

/// The cannon's Cannon Fire: the row's 1 sec cast with no global cooldown, a Holy hit whose crit
/// deals twice the damage (the logs' crits are twice the hit). It takes none of the cannon's own
/// damage bonuses; the target's modifiers apply, as the logs' hits on debuffed targets show.
fn initialize(sim: &mut Sim, cannon: UnitId) {
    let row = must_find(CANNON_FIRE);
    sim.register_spell(
        cannon,
        SpellConfig {
            action_id: ActionId::spell(CANNON_FIRE),
            spell_school: school::HOLY,
            defense_type: DefenseType::Magic,
            proc_mask: ProcMask::SPELL_DAMAGE,
            flags: SpellFlag::IGNORE_ATTACKER_MODIFIERS,
            cast: CastConfig {
                default_cast: Cast {
                    cast_time: row.cast_time(),
                    ..Cast::default()
                },
                ..CastConfig::default()
            },
            damage_multiplier: 1.0,
            threat_multiplier: 1.0,
            // A magic crit is 1.5 times the hit; the cannon's is twice it.
            crit_multiplier_additive: 1.0,
            ..SpellConfig::default()
        },
    );
}

/// The use: the player's spell on the item's cooldowns, a DPS cooldown. What it does, summon the
/// cannon, is the exported `scarlet_cannon` effect.
pub(crate) fn register_use(env: &mut Environment) {
    let unit = env.player;
    for effect in super::shared_on_use::on_use_effects_for(CANNONBALL_RUNNER, env.sim.rules) {
        let cast = super::shared_on_use::on_use_cast(&mut env.sim, unit, &effect);
        let spell = env.sim.register_spell(
            unit,
            SpellConfig {
                action_id: ActionId::item(CANNONBALL_RUNNER),
                proc_mask: ProcMask::EMPTY,
                flags: SpellFlag::NO_ON_CAST_COMPLETE,
                cast,
                ..SpellConfig::default()
            },
        );
        env.sim.add_major_cooldown(
            unit,
            MajorCooldown {
                spell,
                priority: 0,
                cooldown_type: cooldown_type::DPS,
                allow_spell_queueing: false,
                timings: Vec::new(),
            },
        );
    }
}

/// The exported effect of the use: the cannon, how long it stays, and Cannon Fire's rolled
/// damage, twice the row's when every target is Undead.
pub(crate) fn scarlet_cannon_effect(env: &Environment, unrepresented: &mut Vec<String>) -> Value {
    let Some(cannon) = cannon_of(&env.sim, env.player) else {
        unrepresented.push(format!(
            "item {CANNONBALL_RUNNER} has no {CANNON_NAME} to summon"
        ));
        return Value::Null;
    };
    let summon = must_find(SUMMON_SCARLET_CANNON);
    let fire = must_find(CANNON_FIRE).damage_effect();
    let level = env.sim.unit(cannon).level;
    let versus = if super::forever_effect_items::every_target_is(env, CANNON_VERSUS) {
        summon.effect_n(2).base_points
    } else {
        1.0
    };
    let average = fire.average(level) * versus;
    let side = average * fire.variance / 2.0;
    json!({
        "kind": "scarlet_cannon", "item_id": CANNONBALL_RUNNER,
        "pet": env.sim.unit(cannon).label,
        "duration_ns": summon.duration(),
        "cannon_fire_spell_id": CANNON_FIRE,
        "min_damage": average - side, "max_damage": average + side,
        "first_cast_delay_ns": FIRST_CAST_DELAY_MS * MILLISECOND,
        "recast_delay_ns": RECAST_DELAY_MS * MILLISECOND,
    })
}
