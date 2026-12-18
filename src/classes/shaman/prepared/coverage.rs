//! The Shaman part of the prepared v2 build gate: Shaman effects, the effects of Shaman
//! spells and the auras Shaman effects claim. The shared gate is in `engine/coverage.rs`.

use crate::{
    contracts::prepared_v2::{Effect, PreparedV2, Spell},
    engine::coverage::ClassGate,
};

pub(crate) const GATE: ClassGate = ClassGate {
    class: "ClassShaman",
    effects: EFFECTS,
    spell: spell_capability,
    claims,
    limits,
    several_targets: Some(several_targets),
    // What a Shaman does on a hit it takes answers the copy that swung or no target at all:
    // Lightning Shield's orb strikes `result.attacker`, a Water Shield globe gives mana and
    // Improved Stormstrike's reset finishes a cooldown.
    tanks_several_targets: true,
    other_target_casts: Some(crate::engine::coverage::no_limits),
    // A totem that only places its aura takes no target, so a cast on the player drops it
    // as a cast at the target does (a healer's Mana Spring Totem cast at Self, 4 November
    // 2026). The damaging totems are not in this class spell.
    self_spells: &["basic_totem", "elemental_mastery"],
};

/// Shaman effect kinds implemented in Rust and validated against the pinned Go reference.
const EFFECTS: &[&str] = &[
    "chain_lightning",
    "earth_shock",
    "elemental_devastation",
    "elemental_focus",
    "elemental_mastery",
    "fire_nova",
    "flame_shock",
    "flametongue_totem",
    "flametongue_weapon",
    "flurry",
    "frost_shock",
    "frostbrand_weapon",
    "grace_of_air_totem",
    "improved_stormstrike",
    "lava_burst",
    "lightning_bolt",
    "lightning_shield",
    "magma_totem",
    "mana_spring_totem",
    "mana_tide_totem",
    "maelstrom_weapon",
    "rage_of_the_farseer",
    "rockbiter_threat",
    "rockbiter_weapon",
    "searing_totem",
    "stormstrike",
    "strength_of_earth_totem",
    "water_shield",
    "weapon_sync",
    "windfury_totem_self",
    "windfury_weapon",
    // MythicSim's healer sims (Rust only, checked against the client rows, not Go).
    "heals",
];

/// Go `applyRageOfTheFarseer` registers its cast (client 425336) without a class mask.
const RAGE_OF_THE_FARSEER: i32 = 425336;
/// Go `registerLightningShieldSpell` registers its cast without a class mask: the rank the
/// shaman knows, rank 7 (10432) from level 56, rank 6 (10431) from 48, rank 5 (8134) from 40
/// and so on down the client's ladder.
const LIGHTNING_SHIELD: [i32; 7] = [324, 325, 905, 945, 8134, 10431, 10432];
/// Water Shield's cast (client 408510) is registered without a class mask.
const WATER_SHIELD: i32 = 408510;
/// Go `registerRockbiterThreat` registers Rockbiter Weapon Proc (20871) without a class mask.
const ROCKBITER_WEAPON_PROC: i32 = 20871;

/// The effect kind whose implementation executes a Shaman spell.
fn spell_capability(spell: &Spell) -> Option<&'static str> {
    if spell.class_spell.as_deref() == Some("heal") {
        return Some("heals");
    }
    let id = spell.action_id.clone().unwrap_or_default();
    if spell.class_spell.is_none() && id.spell_id == RAGE_OF_THE_FARSEER && id.tag == 0 {
        return Some("rage_of_the_farseer");
    }
    if spell.class_spell.is_none() && LIGHTNING_SHIELD.contains(&id.spell_id) && id.tag == 0 {
        return Some("lightning_shield");
    }
    if spell.class_spell.is_none() && id.spell_id == WATER_SHIELD && id.tag == 0 {
        return Some("water_shield");
    }
    if spell.class_spell.is_none() && id.spell_id == ROCKBITER_WEAPON_PROC && id.tag == 0 {
        return Some("rockbiter_threat");
    }
    match spell.class_spell.as_deref()? {
        "lightning_bolt" | "lightning_bolt_overload" => Some("lightning_bolt"),
        "chain_lightning" | "chain_lightning_overload" => Some("chain_lightning"),
        "flame_shock_direct" | "flame_shock_dot" => Some("flame_shock"),
        "lava_burst" => Some("lava_burst"),
        "elemental_mastery" => Some("elemental_mastery"),
        "fire_nova" => Some("fire_nova"),
        "searing_totem" => Some("searing_totem"),
        "magma_totem" => Some("magma_totem"),
        "flametongue_totem" => Some("flametongue_totem"),
        "earth_shock" => Some("earth_shock"),
        "frost_shock" => Some("frost_shock"),
        "stormstrike_cast" | "stormstrike_damage" => Some("stormstrike"),
        // Lightning Shield's orb, cast when a target's swing spends a charge (Forever's rules).
        "lightning_shield" => Some("lightning_shield"),
        // Strength of Earth, Grace of Air and Mana Spring among the basic totems; `limits` rejects
        // the others.
        "basic_totem" => Some("strength_of_earth_totem"),
        _ => None,
    }
}

/// Aura labels a Shaman effect takes responsibility for, as (unit, label).
fn claims(effect: &Effect) -> Vec<(&'static str, &str)> {
    match effect {
        Effect::ElementalFocus {
            trigger_aura, aura, ..
        }
        | Effect::ElementalDevastation {
            trigger_aura, aura, ..
        }
        | Effect::MaelstromWeapon {
            trigger_aura, aura, ..
        }
        | Effect::Flurry {
            trigger_aura, aura, ..
        } => vec![("player", trigger_aura), ("player", aura)],
        Effect::RageOfTheFarseer { aura, .. }
        | Effect::ElementalMastery { aura, .. }
        | Effect::RockbiterWeapon { aura, .. }
        | Effect::RockbiterThreat { aura, .. }
        | Effect::FrostbrandWeapon {
            trigger_aura: aura, ..
        } => vec![("player", aura)],
        Effect::FlametongueWeapon { hands } => hands
            .iter()
            .map(|hand| ("player", hand.trigger_aura.as_str()))
            .collect(),
        // The reset hears the dodges and parries of a target's swings at the shaman.
        Effect::ImprovedStormstrike {
            trigger_aura,
            aura,
            reset_aura,
            ..
        } => vec![
            ("player", trigger_aura),
            ("player", aura),
            ("player", reset_aura),
        ],
        Effect::Stormstrike { aura, .. } => vec![("target", aura)],
        Effect::LightningShield { aura, .. } | Effect::WaterShield { aura, .. } => {
            vec![("player", aura)]
        }
        Effect::WindfuryWeapon { trigger_aura, .. } => vec![("player", trigger_aura)],
        Effect::FlametongueTotem {
            aura, trigger_aura, ..
        } => vec![("player", aura), ("player", trigger_aura)],
        Effect::WindfuryTotemSelf {
            totem_aura,
            tracking_aura,
            dummy_aura,
            trigger_aura,
            proc_aura,
            ..
        } => vec![
            ("player", totem_aura),
            ("player", tracking_aura),
            ("player", dummy_aura),
            ("player", trigger_aura),
            ("player", proc_aura),
        ],
        _ => Vec::new(),
    }
}

/// Basic totems other than Strength of Earth, Grace of Air, Mana Spring and Windfury have no
/// behavior; under the reference's export a Windfury cast would contest the party's Windfury
/// Totem or a main hand Windfury Weapon, and a Flametongue Totem would share the party totem's benefit, which the runtime does
/// not model. Since the 16 October 2026 beta notes nothing contests a Grace of Air cast.
fn limits(prepared: &PreparedV2, reachable: &[&Spell]) -> Vec<String> {
    let mut reasons = Vec::new();
    let mut known = Vec::new();
    for effect in &prepared.effects {
        match effect {
            Effect::StrengthOfEarthTotem { spell_id, .. } => known.push(*spell_id),
            Effect::GraceOfAirTotem { spell_id, .. } => known.push(*spell_id),
            Effect::ManaSpringTotem { spell_id, .. } => known.push(*spell_id),
            Effect::ManaTideTotem { spell_id, .. } => known.push(*spell_id),
            Effect::WindfuryTotemSelf { spell_id, .. } => known.push(*spell_id),
            _ => {}
        }
    }
    for spell in reachable {
        let Some(id) = spell.action_id.as_ref() else {
            continue;
        };
        if spell.class_spell.as_deref() == Some("basic_totem")
            && (!known.contains(&id.spell_id) || id.tag != 0)
        {
            reasons.push(format!(
                "rotation reaches {id}, a totem without a known behavior"
            ));
        }
        for (index, effect) in prepared.effects.iter().enumerate() {
            // The totem is contested under either set an item swap wears.
            let swapped_contested = prepared.effects.iter().any(|swap| match swap {
                Effect::ItemSwap { swapped, .. } => swapped.iter().any(|change| {
                    change.path == format!("/effects/{index}/contested")
                        && change.value == serde_json::Value::Bool(true)
                }),
                _ => false,
            });
            match effect {
                // Under Forever's rules the runtime keeps a contested totem's trigger off
                // (`one_aura`), so only the reference's export is refused.
                Effect::WindfuryTotemSelf {
                    spell_id,
                    contested,
                    one_aura: false,
                    ..
                } if (*contested || swapped_contested)
                    && *spell_id == id.spell_id
                    && id.tag == 0 =>
                {
                    reasons.push(format!(
                    "rotation reaches {id}, a Windfury Totem that contests the party's or Windfury Weapon"
                    ))
                }
                Effect::FlametongueTotem {
                    spell_id,
                    party_totem: true,
                    ..
                } if *spell_id == id.spell_id && id.tag == 0 => reasons.push(format!(
                    "rotation reaches {id}, a Flametongue Totem beside the party's"
                )),
                _ => {}
            }
        }
    }
    reasons.sort();
    reasons.dedup();
    reasons
}

/// The spells that reach a target past the first in Go and not yet in Rust: none. Chain
/// Lightning, Fire Nova and Magma Totem hit each target as in Go, and Searing Totem and the
/// shocks stay on the first target.
fn several_targets(_prepared: &PreparedV2, reachable: &[&Spell]) -> Vec<String> {
    crate::engine::coverage::spells_reaching_other_targets(reachable, &[])
}
