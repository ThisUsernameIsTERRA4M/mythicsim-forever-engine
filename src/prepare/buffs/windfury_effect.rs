//! The exporter's Windfury Totem effect: tools/oracle-v2/melee_procs.go `meleeProcEffects` appends
//! it last, after the proc effects of items and enchants.

use serde_json::{json, Value};

use super::super::aura_helpers::{CallbackMask, HitOutcome, ProcTrigger};
use super::super::env::Environment;
use super::super::resolve_proc::{chance, proc_trigger};
use super::super::sim::Rules;
use super::super::sim::SECOND;
use super::super::spell::{ProcMask, SpellFlag};
use super::super::spelldata::{find, must_find};

/// Go `outcomeNames`: the names of the outcome bits a listener hears. A single bit's name is the
/// one `HitOutcome.String()` answers; a partial resist bit alone names nothing.
fn outcome_names(outcome: HitOutcome) -> Vec<&'static str> {
    (0..16)
        .map(|bit| 1u16 << bit)
        .filter(|flag| outcome.0 & flag != 0)
        .map(|flag| match flag {
            f if f == HitOutcome::MISS.0 => "Miss",
            f if f == HitOutcome::DODGE.0 => "Dodge",
            f if f == HitOutcome::PARRY.0 => "Parry",
            f if f == HitOutcome::BLOCK.0 => "Block",
            f if f == HitOutcome::GLANCE.0 => "Glance",
            f if f == HitOutcome::CRIT.0 => "Crit",
            f if f == HitOutcome::HIT.0 => "Hit",
            f if f == HitOutcome::CRUSH.0 => "Crush",
            _ => "Empty",
        })
        .collect()
}

/// Go `callbackNames`.
fn callback_names(callback: CallbackMask) -> Vec<&'static str> {
    [
        (CallbackMask::ON_SPELL_HIT_DEALT, "on_spell_hit_dealt"),
        (CallbackMask::ON_SPELL_HIT_TAKEN, "on_spell_hit_taken"),
        (
            CallbackMask::ON_PERIODIC_DAMAGE_DEALT,
            "on_periodic_damage_dealt",
        ),
        (CallbackMask::ON_HEAL_DEALT, "on_heal_dealt"),
        (
            CallbackMask::ON_PERIODIC_HEAL_DEALT,
            "on_periodic_heal_dealt",
        ),
        (CallbackMask::ON_CAST_COMPLETE, "on_cast_complete"),
        (CallbackMask::ON_APPLY_EFFECTS, "on_apply_effects"),
        (
            CallbackMask::ON_PERIODIC_DAMAGE_TAKEN,
            "on_periodic_damage_taken",
        ),
    ]
    .into_iter()
    .filter(|(mask, _)| callback.matches(*mask))
    .map(|(_, name)| name)
    .collect()
}

/// Go `procTriggerSpells`: the positions in the spellbook of the spells a trigger hears.
fn proc_trigger_spells(env: &Environment, trigger: &ProcTrigger) -> Vec<usize> {
    env.sim
        .unit(env.player)
        .spellbook
        .iter()
        .enumerate()
        .filter(|(_, spell)| trigger.matches_spell(env.sim.spell(**spell)))
        .map(|(position, _)| position)
        .collect()
}

/// tools/oracle-v2/melee_procs.go `windfuryTriggerSpells`: the spells a Windfury Totem trigger
/// hears once `buffs.NarrowWindfuryProc` has narrowed it to the main hand, as the totem's driver
/// does (`WindfuryTotemMainHandOnly`). The narrowing keeps main hand attacks and off hand
/// specials, and its extra condition refuses an off hand special when the character wields an
/// off hand weapon: a shield strike is a main hand attack to the server.
///
/// Under Forever's rules the trigger hears main hand autos, extra swings included, and the main
/// hand strike of every melee ability. Blizzard's WoW Forever hotfixes of 13 November 2026:
/// "Windfury Totem is now correctly activated by all melee abilities even if it doesn't involve
/// your main hand weapon", with the developers' note "Strikes from abilities that involve your
/// offhand weapon like Whirlwind or Mutilate do not have a chance to activate Windfury. The
/// main-hand strike from those abilities still does." Until then only an ability whose client
/// row needs a main hand weapon (`Attributes[3]` 0x400) or goes off in place of the next swing
/// (`Attributes[0]` 0x4) rolled it: in combat logs taken before the hotfix Bloodthirst rolled 0
/// of 45, Whirlwind 0 of 55 and 0 of 279, Overpower 0 of 97 and Holy Strike 0 of 78, while
/// Mortal Strike procs it 29 times in 150 and Maul, which goes off on the next swing, 27.2% of
/// the time. No off hand special hears it.
///
/// A triggered hit is not an ability and stays out unless its row carries one of the two flags:
/// a seal's proc, Windfury Weapon's strikes and the Sweeping Strikes hit, each a Passive Spell.
/// Whether the game rolls the totem on those is not stated and needs a log taken after the
/// hotfix, as does the chance, which stays the autos' 20% for abilities.
///
/// The hotfixes of 16 November 2026 take Shield Slam and Shield Bash back out ("Fixed an issue
/// where Shield Slam, Shield Bash, and Shieldsworn empowered Holy Strikes could attempt to
/// activate Windfury Totem"). With Shieldsworn every Holy Strike is that empowered strike: the
/// talent's tooltip (1328544) says "Holy Strike now strikes with your shield", so a Paladin with
/// the talent and a shield to block with rolls no totem from Holy Strike either (the class's
/// `PrepAgent::windfury_totem_skips`).
pub(crate) fn windfury_trigger_spells(env: &Environment, trigger: &ProcTrigger) -> Vec<usize> {
    let forever = env.sim.rules == Rules::Forever;

    let mut trigger = trigger.clone();
    let hands = if forever {
        ProcMask::MELEE_MH.0
    } else {
        ProcMask::MELEE_MH.0 | ProcMask::MELEE_OH_SPECIAL.0
    };
    trigger.proc_mask = ProcMask(trigger.proc_mask.0 & hands);
    let has_oh_weapon = env.sim.oh_weapon(env.player).is_some();
    env.sim
        .unit(env.player)
        .spellbook
        .iter()
        .enumerate()
        .filter(|(_, spell)| {
            let spell = env.sim.spell(**spell);
            if !trigger.matches_spell(spell) {
                return false;
            }
            if forever {
                let row = find(spell.action_id.spell_id);
                if matches!(row.name.as_str(), "Shield Slam" | "Shield Bash") {
                    return false;
                }
                if env.agent.windfury_totem_skips(&env.sim, env.player, spell) {
                    return false;
                }
                // Every ability's main hand strike since the hotfixes of 13 November 2026. A
                // triggered hit, which carries Passive Spell, still needs the row's flags.
                return spell.proc_mask.matches(ProcMask::MELEE_MH_AUTO)
                    || row.requires_main_hand()
                    || row.on_next_swing()
                    || !spell.flags.matches(SpellFlag::PASSIVE_SPELL);
            }
            !(spell.proc_mask.matches(ProcMask::MELEE_OH_SPECIAL) && has_oh_weapon)
        })
        .map(|(position, _)| position)
        .collect()
}

/// buffs/drivers.go `driveWindfuryTotem`: the totem aura, refreshed every 5 seconds, holds a
/// trigger that can grant charges of attack power and cast an extra main hand attack; the
/// charges are spent by landed autos, or under Forever's rules by every auto but the one that
/// fired the proc. Triggers resolve from client rows as Go resolves them.
///
/// `meleeProcEffects` has to call this where Go does, as its last effect.
#[allow(dead_code)]
pub(crate) fn windfury_totem_effect(
    env: &Environment,
    unrepresented: &mut Vec<String>,
) -> Option<Value> {
    let player = env.player;
    let sim = &env.sim;
    let totem = sim.get_aura(player, "Windfury Totem")?;
    let proc_aura = sim.get_aura(player, "Windfury Totem (External)");
    let trigger_aura = sim.get_aura(player, "Windfury Totem Trigger");
    // The extra attack a caster registers from an empty main hand configuration has no
    // OtherActionAttack, so it is not found here.
    let extra = sim.unit(player).spellbook.iter().rposition(|spell| {
        let id = &sim.spell(*spell).action_id;
        id.other_id == "OtherActionAttack" && id.tag == 25584 && id.spell_id == 0 && id.item_id == 0
    });
    // Since the 16 October 2026 beta notes the party's Grace of Air stands beside Windfury Totem:
    // no air totem slot joins them.
    let grant = proc_trigger(sim, Some(player), must_find(10612), &[]);
    let spend = proc_trigger(sim, Some(player), must_find(10610), &[chance(1.0)]);
    let grant_spells = windfury_trigger_spells(env, &grant);
    // Without melee autos Go registers no extra attack, and nothing the character casts can
    // trigger the totem then, as for a caster.
    let (Some(proc_aura), Some(trigger_aura)) = (proc_aura, trigger_aura) else {
        unrepresented.push("Windfury Totem is incomplete".to_string());
        return None;
    };
    if extra.is_none() && !grant_spells.is_empty() {
        unrepresented.push("Windfury Totem is incomplete".to_string());
        return None;
    }
    let grant_callbacks = callback_names(grant.callback);
    let spend_callbacks = callback_names(spend.callback);
    if grant.dpm.is_some()
        || grant_callbacks != ["on_spell_hit_dealt"]
        || spend_callbacks != ["on_spell_hit_dealt"]
    {
        unrepresented.push("Windfury Totem's triggers listen to other callbacks".to_string());
    }
    let mut effect = json!({
        "kind": "windfury_totem", "totem_aura": sim.aura(totem).label, "period_ns": 5 * SECOND,
        "trigger_aura": sim.aura(trigger_aura).label, "trigger_spells": grant_spells,
        "trigger_outcome": outcome_names(grant.outcome), "trigger_proc_chance": grant.proc_chance,
        "proc_aura": sim.aura(proc_aura).label, "spend_spells": proc_trigger_spells(env, &spend),
        "spend_outcome": outcome_names(spend.outcome),
        "trigger_require_damage": grant.require_damage_dealt,
        "spend_require_damage": spend.require_damage_dealt,
    });
    if let Some(extra) = extra {
        effect["extra_attack_spell"] = json!(extra);
    }
    // Forever combat logs: a landed hit that deals no damage rolls the totem (Sunder Armor
    // applications at 15%), the auto that fires it spends no charge (the next off hand auto
    // keeps the attack power, 46 of 47), and a missed auto spends one (8 of 8).
    if sim.rules == Rules::Forever {
        effect["trigger_require_damage"] = json!(false);
        effect["spend_require_damage"] = json!(false);
        effect["trigger_spends_no_charge"] = json!(true);
        effect["any_outcome_spends"] = json!(true);
        // Since the hotfixes of 13 November 2026 the proc is a weapon strike, so the charges
        // above are never granted (docs/mechanics.md, the hotfixes of 13 November 2026).
        effect["strike_attack_power"] = json!(super::generated::WINDFURY_TOTEM.known_value(0));
    }
    Some(effect)
}
