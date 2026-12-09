//! Juju Flurry, a MythicSim Rust-only consumable beyond the Go reference pin: the request's
//! `jujuFlurry` flag has the character use item 12450 whenever its cooldown is ready, from the
//! pull on, as a major cooldown.
//!
//! The pinned game data (`data/spells.jsonl`, `data/consumables.jsonl`) holds neither the item nor
//! its spell, so the values below are the live client's as Wowhead Forever shows them (client
//! 1.60.1, read 9 December 2026), restated as literals the way Oil of Immolation's are:
//!
//! - Item 12450 "Juju Flurry" (item level 60, binds when picked up): "Use: Increases the target's
//!   attack speed by 3% for 20 sec. (1 Min Cooldown)". Its item cooldown is 60,000 ms and it
//!   names no cooldown category, as Juju Power (12451) and Juju Might (12460) name none, so it
//!   shares a timer with no other item: not the potions', not the other Jujus'.
//! - Spell 16322 "Juju Flurry": Apply Aura: Mod Attack Speed (aura 9), value 3, for 20 sec; a
//!   Magic buff, instant, no global cooldown, no cost. Aura 9 speeds up melee swings only (as
//!   `spelldata::speed` maps it for every client row), not Auto Shot and not casts, and like
//!   every attack speed aura it multiplies with the others (Flurry, Windfury Totem's haste,
//!   enchants, Berserking): the row names no group it would be exclusive in.
//! - The row is flagged "Cannot be used while shapeshifted", so a Druid, who fights in a form,
//!   never uses it: the flag registers nothing for one.

use serde_json::{json, Value};

use crate::contracts::prepared_v2::ActionId;

use super::character::{cooldown_type, MajorCooldown};
use super::env::Environment;
use super::sim::{AuraConfig, Cooldown, Duration, SpellId, SECOND};
use super::spell::{CastConfig, SpellConfig, SpellFlag};

/// Item 12450 "Juju Flurry", the use's action.
pub(crate) const ITEM: i32 = 12450;
/// Its use spell 16322, the aura's action.
pub(crate) const USE_SPELL: i32 = 16322;
/// The aura's label.
pub(crate) const AURA: &str = "Juju Flurry";
/// The aura's duration: 20 sec.
const DURATION: Duration = 20 * SECOND;
/// The item's own cooldown: 1 min.
const COOLDOWN: Duration = 60 * SECOND;
/// The melee attack speed multiplier while the aura is up: aura 9 at 3%.
pub(crate) const MELEE_MULTIPLIER: f64 = 1.03;

/// `jujuFlurry`: the item use, a major cooldown on its own one minute timer, and the aura it
/// activates. A Druid registers nothing (the item cannot be used in a form).
pub(crate) fn register_juju_flurry(env: &mut Environment) {
    let unit = env.player;
    if env.sim.character(unit).class == "ClassDruid" {
        return;
    }
    let aura = env.sim.register_aura(
        unit,
        AuraConfig {
            label: AURA.to_string(),
            action_id: Some(ActionId::spell(USE_SPELL)),
            duration: DURATION,
            ..AuraConfig::default()
        },
    );
    env.sim.attach_multiply_melee_speed(aura, MELEE_MULTIPLIER);
    let timer = env.sim.new_timer(unit);
    let spell = env.sim.register_spell(
        unit,
        SpellConfig {
            action_id: ActionId::item(ITEM),
            flags: SpellFlag::NO_ON_CAST_COMPLETE,
            cast: CastConfig {
                cd: Cooldown {
                    timer: Some(timer),
                    duration: COOLDOWN,
                },
                ..CastConfig::default()
            },
            related_self_buff: Some(aura),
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

/// The `speed_on_use` effect of the Juju Flurry use: its aura multiplies melee speed alone.
/// `None` for any other spell, or when the use has no aura.
pub(crate) fn juju_flurry_effect(env: &Environment, spell: SpellId) -> Option<Value> {
    if env.sim.spell(spell).action_id != ActionId::item(ITEM) {
        return None;
    }
    let aura = env.sim.spell(spell).related_self_buff?;
    Some(json!({
        "kind": "speed_on_use", "item_id": ITEM, "aura": env.sim.aura(aura).label,
        "melee_multiplier": MELEE_MULTIPLIER, "ranged_multiplier": 1.0, "cast_multiplier": 1.0,
    }))
}
