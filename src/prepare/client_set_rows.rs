//! The bonuses of the client's item sets that neither the reference (`item_sets::set_bonuses`) nor
//! a client set module (`item_sets::client_sets`) owns, for damage and tank sims under Forever's
//! rules. Healer sims read the same rows through `healer_gear`.
//!
//! These are the client's ItemSetSpell rows (`forever_set_spells_generated`). Most of the Premier
//! PvP sets of 16 December 2026 are among them: every Threads, Regalia, Raiment and Vestments
//! variant, and most Sanctuary, Aegis, Refuge, Investiture, Wildhide, Vindication, Earthshaker,
//! Wartide and Thunderfist variants. Before this module none of their bonuses reached a damage or
//! tank sim.
//!
//! A bonus is applied when the engine models all of its row. Two kinds of row are modelled:
//!
//! - **Plain stat rows** ([`PLAIN_AURAS`]): stats, spell damage and healing, attack power,
//!   ratings, resistances, mana per 5, hit and crit. The client parser applies them.
//! - **Rows with their own handler** ([`BY_SPELL`]): spell mods on Immolate and the Shaman's
//!   Shocks, and Feral movement speed. A client spell mod names its spells by the client's
//!   class mask, and the engine registers these spells with its own masks, so each handler
//!   uses the engine's mask. A row that changes a spell the engine has no spell for (Blink,
//!   Gouge, Psychic Scream, Hammer of Justice) is listed by name and changes
//!   nothing.
//!
//! Any other row (procs, dummies, class scripts) is not applied. The app marks such bonuses "Not
//! simulated" (`scripts/build-forever-item-sets.py` in the app repo reads [`PLAIN_AURAS`] and
//! [`BY_SPELL`] for this).

use super::dbcenums;
use super::env::Environment;
use super::parse_effects::{applies_aura, parse_effects, ParseOptions};
use super::sim::{AuraId, UnitId};
use super::spell_mod::{SpellModConfig, SpellModType};
use super::spelldata::store::must_find;
use super::spelldata::Spell as Row;
use crate::data::tables::tables;

/// The aura types of a plain stat row: the client parser applies each as a stat. A row is plain
/// when every effect applies one of these auras.
pub(crate) const PLAIN_AURAS: &[i32] = &[
    dbcenums::A_MOD_DAMAGE_DONE,
    dbcenums::A_MOD_RESISTANCE,
    dbcenums::A_MOD_STAT,
    dbcenums::A_MOD_WEAPON_CRIT_PERCENT,
    dbcenums::A_MOD_HIT_CHANCE,
    dbcenums::A_MOD_SPELL_HIT_CHANCE,
    dbcenums::A_MOD_SPELL_CRIT_CHANCE,
    dbcenums::A_MOD_POWER_REGEN,
    dbcenums::A_MOD_ATTACK_POWER,
    dbcenums::A_MOD_RANGED_ATTACK_POWER,
    dbcenums::A_MOD_HEALING_DONE,
    dbcenums::A_MOD_RATING,
    dbcenums::A_MOD_CRIT_PCT,
];

/// How a bonus row with its own handler is applied.
#[derive(Clone, Copy)]
pub(crate) enum Bonus {
    /// The handler applies the row on the bonus's status aura.
    Apply(fn(&mut Environment, AuraId, &'static Row)),
    /// The row changes only this spell, which the engine does not register, so it changes nothing.
    NoSpell(&'static str),
}

/// The bonus rows with their own handler, by bonus spell.
pub(crate) const BY_SPELL: &[(i32, Bonus)] = &[
    // Shaman Shock Crit Bonus: +2% crit on Earth, Flame and Frost Shock.
    (22804, Bonus::Apply(shock_crit)),
    // Immolate Cast Time Reduction: -0.2 sec on Immolate's cast and its global cooldown.
    (23047, Bonus::Apply(immolate_cast_time)),
    // Feral Move Speed Increase: +15% movement speed in Cat, Travel, Bear and Dire Bear Form.
    (23218, Bonus::Apply(feral_move_speed)),
    (23025, Bonus::NoSpell("Blink")),
    (23044, Bonus::NoSpell("Psychic Scream")),
    (23048, Bonus::NoSpell("Gouge")),
    (23302, Bonus::NoSpell("Hammer of Justice")),
];

/// How the engine models a bonus spell's row, or `None` for a row it does not model.
pub(crate) fn model(spell: i32) -> Option<Bonus> {
    if let Some(&(_, bonus)) = BY_SPELL.iter().find(|(id, _)| *id == spell) {
        return Some(bonus);
    }
    let row = must_find(spell);
    let plain = !row.effects.is_empty()
        && row
            .effects
            .iter()
            .all(|effect| applies_aura(effect.effect_type) && PLAIN_AURAS.contains(&effect.aura));
    // The parser must apply every effect, so a bonus is never applied in part
    // (`every_reached_plain_row_parses_in_full` holds this for the sets this module reaches).
    let full = || {
        let parsed = super::parse_effects::dry_run(row, ParseOptions::default());
        parsed.skipped.is_empty() && parsed.applied.len() == row.effects.len()
    };
    (plain && full()).then_some(Bonus::Apply(plain_row))
}

/// The client set bonuses a damage or tank sim's equipment reaches, applied on a permanent
/// `"<set> <n>P"` status aura each.
pub(crate) fn apply(env: &mut Environment) {
    let unit = env.player;
    let go = &tables().item_sets;
    for (set_id, name, pieces) in equipped_sets(&env.sim, unit) {
        if super::item_sets::find_set(go, set_id, &name).is_some()
            || super::item_sets::is_client_set(set_id, &name)
        {
            continue;
        }
        let label = super::healer_gear::set_name(set_id)
            .unwrap_or(&name)
            .to_string();
        for &(_, needed, spell) in super::healer_gear::set_bonuses(set_id) {
            if needed > pieces {
                continue;
            }
            let Some(bonus) = model(spell) else {
                continue;
            };
            let aura = env
                .sim
                .register_permanent_gear_aura(unit, format!("{label} {needed}P"));
            if let Bonus::Apply(apply) = bonus {
                apply(env, aura, must_find(spell));
            }
        }
    }
}

/// The equipped items' client sets, as (set ID, the name the items carry, pieces), in slot order.
/// The client counts a piece toward its own set ID only: Premier Warlord's Magus Raiment (set 387)
/// and Season of Discovery's General's Silk Boots (set 1727) both name "Warlord's Regalia" and are
/// not two pieces of one set. An item with no set ID has no client rows to read.
fn equipped_sets(sim: &super::sim::Sim, unit: UnitId) -> Vec<(i32, String, i32)> {
    let mut sets: Vec<(i32, String, i32)> = Vec::new();
    for item in sim.character(unit).equipment.iter() {
        if item.id == 0 || item.set_id == 0 {
            continue;
        }
        match sets.iter_mut().find(|(id, _, _)| *id == item.set_id) {
            Some(set) => set.2 += 1,
            None => sets.push((item.set_id, item.set_name.clone(), 1)),
        }
    }
    sets
}

/// A plain stat row through the client parser.
fn plain_row(env: &mut Environment, aura: AuraId, row: &'static Row) {
    let unit = env.player;
    let parsed = parse_effects(&mut env.sim, Some(unit), aura, row, ParseOptions::default());
    debug_assert!(
        parsed.skipped.is_empty(),
        "plain set bonus row {} left effects {:?}",
        row.id,
        parsed.skipped
    );
}

fn spell_mod(env: &mut Environment, aura: AuraId, config: SpellModConfig) {
    env.sim.attach_spell_mod(aura, config);
}

fn shock_crit(env: &mut Environment, aura: AuraId, row: &'static Row) {
    spell_mod(
        env,
        aura,
        SpellModConfig {
            kind: SpellModType::BonusCritPercent,
            class_mask: crate::classes::shaman::prepare::masks::SHOCK,
            float_value: row.effect_n(1).base_value(),
            ..SpellModConfig::default()
        },
    );
}

/// The row's two effects: the cast time (`SPELLMOD_CASTING_TIME`) and the global cooldown
/// (`SPELLMOD_GLOBAL_COOLDOWN`) of the cast, not of its periodic damage.
fn immolate_cast_time(env: &mut Environment, aura: AuraId, row: &'static Row) {
    for effect in &row.effects {
        let kind = match effect.misc {
            dbcenums::SPELLMOD_CASTING_TIME => SpellModType::CastTimeFlat,
            dbcenums::SPELLMOD_GLOBAL_COOLDOWN => SpellModType::GlobalCooldownFlat,
            other => panic!("Immolate Cast Time Reduction names spell mod {other}"),
        };
        spell_mod(
            env,
            aura,
            SpellModConfig {
                kind,
                class_mask: crate::classes::warlock::prepare::masks::IMMOLATE,
                time_value: effect.time_value(),
                ..SpellModConfig::default()
            },
        );
    }
}

/// The client's Cat (1), Travel (3), Bear (5) and Dire Bear (8) Form, as the row's stance mask
/// names them. The engine registers Cat Form and Bear Form (which is Dire Bear Form at level 60).
const FERAL_FORMS: &[&str] = &["Cat Form", "Bear Form", "Dire Bear Form", "Travel Form"];

/// A passive movement speed bonus while a form the row names is up. The forms are registered with
/// the talents, after the gear, so the bonus attaches to them before the sim is finalized. Only
/// the best passive movement speed applies, as in Go: Cat Form's own 25% keeps its place, so the
/// bonus is Bear Form's (and Dire Bear Form's, which the engine registers as Bear Form).
fn feral_move_speed(env: &mut Environment, _aura: AuraId, row: &'static Row) {
    let unit: UnitId = env.player;
    let bonus = row.effect_n(1).percent();
    env.pre_finalize
        .push(std::rc::Rc::new(move |env: &mut Environment| {
            for form in FERAL_FORMS {
                if let Some(aura) = env.sim.get_aura(unit, form) {
                    env.sim.new_passive_movement_speed_effect(aura, bonus);
                }
            }
        }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{CLIENT_ITEMS, ITEMS, LIVE_ITEMS};
    use serde_json::Value;
    use std::collections::BTreeMap;

    /// The sets of the item data that this module reaches, as set ID to (name, whether a piece is
    /// a Premier PvP item), and so the bonus rows it reads.
    fn reached_sets() -> BTreeMap<i32, (String, bool)> {
        let go = &tables().item_sets;
        let mut sets: BTreeMap<i32, (String, bool)> = BTreeMap::new();
        for table in [&ITEMS, &CLIENT_ITEMS, &LIVE_ITEMS] {
            for key in table.keys() {
                let item: Value = serde_json::from_str(table.row(key).unwrap()).unwrap();
                let id = item["set_id"].as_i64().unwrap_or(0) as i32;
                let name = item["set_name"].as_str().unwrap_or("");
                if id == 0
                    || super::super::item_sets::find_set(go, id, name).is_some()
                    || super::super::item_sets::is_client_set(id, name)
                {
                    continue;
                }
                let premier = item["name"].as_str().unwrap_or("").starts_with("Premier ");
                let entry = sets.entry(id).or_insert((name.to_string(), false));
                entry.1 |= premier;
            }
        }
        sets
    }

    /// A reached row whose auras are all plain is one the parser applies in full, so the app's
    /// rule (every aura in [`PLAIN_AURAS`], or a [`BY_SPELL`] handler) is the engine's.
    #[test]
    fn every_reached_plain_row_parses_in_full() {
        let reached = reached_sets();
        for &(set, _, spell) in super::super::forever_set_spells_generated::SET_BONUSES {
            let row = must_find(spell);
            let plain = !row.effects.is_empty()
                && row.effects.iter().all(|effect| {
                    applies_aura(effect.effect_type) && PLAIN_AURAS.contains(&effect.aura)
                });
            if !reached.contains_key(&set) || BY_SPELL.iter().any(|(id, _)| *id == spell) || !plain
            {
                continue;
            }
            let parsed = super::super::parse_effects::dry_run(row, ParseOptions::default());
            assert!(
                parsed.skipped.is_empty() && parsed.applied.len() == row.effects.len(),
                "set {set} spell {spell} {}: applied {:?}, skipped {:?}",
                row.name,
                parsed.applied.len(),
                parsed.skipped
            );
        }
    }

    /// Every bonus of every Premier PvP set this module reaches is modelled: none is left to the
    /// "Not simulated" flag.
    #[test]
    fn every_premier_set_bonus_is_modelled() {
        let mut premier = 0;
        for (id, (name, is_premier)) in reached_sets() {
            if !is_premier {
                continue;
            }
            premier += 1;
            for &(_, pieces, spell) in super::super::healer_gear::set_bonuses(id) {
                assert!(
                    model(spell).is_some(),
                    "{name} ({id}) {pieces}P spell {spell} {} is not modelled",
                    must_find(spell).name
                );
            }
        }
        // 43 Premier sets the reference does not register (16 December 2026).
        assert_eq!(premier, 43);
    }

    /// Each handler is for a row a reached set has, and names the row's spell.
    #[test]
    fn every_handler_has_a_set_that_reaches_it() {
        let reached = reached_sets();
        for (spell, _) in BY_SPELL {
            assert!(
                super::super::forever_set_spells_generated::SET_BONUSES
                    .iter()
                    .any(|(set, _, bonus)| bonus == spell && reached.contains_key(set)),
                "no reached set has spell {spell}"
            );
        }
        let name = |spell: i32| must_find(spell).name.as_str();
        assert_eq!(name(22804), "Shaman Shock Crit Bonus");
        assert_eq!(name(23047), "Immolate Cast Time Reduction");
        assert_eq!(name(23218), "Feral Move Speed Increase");
        for (spell, bonus) in BY_SPELL {
            if let Bonus::NoSpell(target) = bonus {
                assert!(name(*spell).starts_with(target), "{spell} {}", name(*spell));
            }
        }
    }
}
