//! MythicSim's healer sims under Forever's rules: the share of each heal that real healers
//! overheal, so healing per second counts the healing that lands, not every heal in full.
//!
//! Except for Holy Binding, the shares are measured on Forever's level 30 beta logs on foreverlogs.gg (1 to 24 October
//! 2026, 74 public reports, `validation/2026-10-24-healer-overheal.json`): each heal's
//! overhealing over its total healing, pooled over every Holy and Discipline Priest, Holy
//! Paladin, Restoration Druid and Restoration Shaman who cast it. A heal those logs do not hold,
//! above level 30 or a talent nobody took yet, takes the pooled share of heals of its kind:
//! one player at once, over time, or a group.
//!
//! Shields keep their whole absorb: Power Word: Shield's absorbs per cast in the same logs come
//! to about 85% to 98% of what a cast can absorb. A heal of a healer's that the table does not
//! name (a potion, a trinket) counts in full, as does every heal of a damage or tank spec.

use serde_json::{json, Value};

use super::spelldata::store::find;
use super::Refusal;
use crate::contracts::request::Message;

/// The player specs whose sims are MythicSim's healer sims.
const HEALER_SPECS: &[&str] = &[
    "holy_paladin",
    "healer_priest",
    "restoration_druid",
    "restoration_shaman",
];

/// Measured shares, by the heal's client name. Regrowth's direct heal and its ticks share one
/// log row, so they share one share; Healing Stream Totem's is its heal's.
const MEASURED: &[(&str, f64)] = &[
    // The copied heal lands on the priest. Three raid kills recorded 142084 overhealing
    // and 19721 effective healing.
    ("Holy Binding", 142084.0 / 161805.0),
    ("Renew", 0.1606),
    ("Rejuvenation", 0.1776),
    ("Heal", 0.0388),
    ("Healing Wave", 0.0544),
    ("Regrowth", 0.1115),
    ("Flash of Light", 0.0699),
    ("Holy Light", 0.1024),
    ("Healing Touch", 0.0542),
    ("Lesser Heal", 0.0539),
    ("Healing Stream Totem", 0.6346),
    ("Flash Heal", 0.0102),
    ("Lesser Healing Wave", 0.0608),
    ("Prayer of Healing", 0.2300),
    ("Swiftmend", 0.0160),
    ("Holy Shock", 0.0658),
    ("Lay on Hands", 0.1459),
];

/// The pooled share of the measured heals on one player at once: Heal, Healing Wave, Flash of
/// Light, Holy Light, Healing Touch, Lesser Heal, Flash Heal, Lesser Healing Wave, Swiftmend and
/// Holy Shock.
const DIRECT: f64 = 0.0537;
/// The pooled share of the measured heals over time on one player: Renew and Rejuvenation.
const OVER_TIME: f64 = 0.1671;
/// The pooled share of the measured group heals: Prayer of Healing and Tranquility.
const GROUP: f64 = 0.2458;

/// Heals the logs do not hold, by the kind of heal they are. Prayer of Mending heals the next
/// player hurt, a heal on one player at once.
const ESTIMATED: &[(&str, f64)] = &[
    ("Greater Heal", DIRECT),
    ("Binding Heal", DIRECT),
    ("Prayer of Mending", DIRECT),
    ("Riptide", OVER_TIME),
    ("Chain Heal", GROUP),
    ("Tranquility", GROUP),
    ("Penance", DIRECT),
    ("Desperate Prayer", DIRECT),
    ("Wild Growth", GROUP),
    ("Light's Vigil", GROUP),
    // Bloom heals the player a heal over time just ended on, at once and for its Spirit: the
    // calibration sample predates Bloom, so the default is the direct healing estimate.
    ("Bloom", DIRECT),
];

/// Heals whose spell id has no client row of its own, by their class spell: the Holy Paladin's
/// Holy Shock heal runs under the Go reference's 25903, and the Druid's Bloom under its
/// triggered heal (1328622).
const CLASS_SPELLS: &[(&str, &str)] = &[("holy_shock_heal", "Holy Shock"), ("bloom", "Bloom")];

/// Whether the player's spec is one of MythicSim's healer sims.
pub(crate) fn is_healer(player: &Message) -> bool {
    player
        .oneof("spec")
        .is_some_and(|(spec, _)| HEALER_SPECS.contains(&spec))
}

/// The overhealing share of a heal by its client name, when the table names it.
pub(crate) fn share(name: &str) -> Option<f64> {
    MEASURED
        .iter()
        .chain(ESTIMATED)
        .find(|(heal, _)| *heal == name)
        .map(|&(_, share)| share)
}

/// Relative number of raid members per healer. Bound the estimate to the observed Onyxia
/// range (39 players with ten or seven healers). Six calibration kills had a median of 37/7.
pub(crate) fn onyxia_druid_demand(
    encounter: Option<&Message>,
    player: &Message,
    boss: i32,
) -> Result<Option<f64>, Refusal> {
    let Some(encounter) = encounter else {
        return Ok(None);
    };
    let size = encounter.i32("onyxia_raid_size");
    let healers = encounter.i32("onyxia_healers");
    if size == 0 && healers == 0 {
        return Ok(None);
    }
    if boss != 10184 || !player.has("restoration_druid") {
        return Err(Refusal::new(
            "onyxia_roster",
            "the Onyxia healing roster needs a level 60 Restoration Druid on Onyxia".into(),
        ));
    }
    if !(1..=40).contains(&size) || !(1..=size).contains(&healers) {
        return Err(Refusal::new(
            "onyxia_roster",
            "the raid needs 1 to 40 players and at least one healer, included in the raid size"
                .into(),
        ));
    }
    let members_per_healer = (f64::from(size) / f64::from(healers)).clamp(39.0 / 10.0, 39.0 / 7.0);
    Ok(Some(members_per_healer / (37.0 / 7.0)))
}

/// Effective fractions before 120 seconds and for the rest of the Onyxia fight.
/// Keep unmeasured Shaman ranks on the usual per-spell estimates.
fn onyxia_shaman_healing(id: i32) -> Option<(f64, f64)> {
    Some(match id {
        1_239_243 => (0.38, 0.39), // Riptide
        10623 => (0.37, 0.69),     // Chain Heal
        10622 => (0.33, 0.58),
        1064 => (0.47, 0.54),
        10468 => (0.47, 0.78), // Lesser Healing Wave
        10466 => (0.47, 0.80),
        10396 => (0.57, 0.65), // Healing Wave
        10395 => (0.30, 0.64),
        8005 => (0.34, 0.55),
        959 => (0.40, 0.46),
        _ => return None,
    })
}

// Both healing Priest specializations use healer_priest. Only Holy builds with
// more points in Holy than either other tree were in the Flash Heal and Renew samples.
fn holy_priest(player: &Message) -> bool {
    if !player.has("healer_priest") {
        return false;
    }
    let mut trees = player.str("talents_string").split('-').map(|tree| {
        tree.chars()
            .filter_map(|digit| digit.to_digit(10))
            .sum::<u32>()
    });
    let discipline = trees.next().unwrap_or_default();
    let holy = trees.next().unwrap_or_default();
    let shadow = trees.next().unwrap_or_default();
    holy > discipline && holy > shadow
}

/// The player's `overheal` entries: one for each heal of a healer sim's spellbook whose client
/// name, or class spell, the table holds, none for any other spec.
pub(crate) fn export(
    player: &Message,
    spells: &Value,
    boss: i32,
    demand: Option<f64>,
) -> Vec<Value> {
    if !is_healer(player) {
        return Vec::new();
    }
    let mut entries: Vec<Value> = Vec::new();
    let mut seen = Vec::new();
    for spell in spells.as_array().into_iter().flatten() {
        let Some(id) = spell["action_id"]["spell_id"].as_i64() else {
            continue;
        };
        let Ok(id) = i32::try_from(id) else {
            continue;
        };
        let heals = spell["proc_mask"]
            .as_array()
            .is_some_and(|masks| masks.iter().any(|mask| mask == "ProcMaskSpellHealing"));
        if id == 0 || !heals || seen.contains(&id) {
            continue;
        }
        seen.push(id);
        if boss == 10184 && player.has("restoration_shaman") {
            if let Some((early, late)) = onyxia_shaman_healing(id) {
                entries.push(json!({
                    "spell_id": id,
                    "fraction": 1.0 - late,
                    "opening": {
                        "until": 120 * crate::core::time::NS_PER_SECOND,
                        "fraction": 1.0 - early
                    }
                }));
                continue;
            }
        }
        // Rank 7 Flash Heal on Onyxia. The share changes when the heal lands.
        if (boss, id) == (10184, 10917) && holy_priest(player) {
            entries.push(json!({
                "spell_id": id,
                "fraction": 0.16,
                "opening": {
                    "until": 120 * crate::core::time::NS_PER_SECOND,
                    "fraction": 0.49
                }
            }));
            continue;
        }
        // Rank 3 Prayer of Mending on Onyxia. The first 120 seconds and the
        // rest of the calibration kill have distinct overhealing shares.
        // The event totals and independent comparisons are in docs/mechanics.md.
        if (boss, id) == (10184, 1_240_827) {
            entries.push(json!({
                "spell_id": id,
                "fraction": 111_107.0 / (205_954.0 + 111_107.0),
                "opening": {
                    "until": 120 * crate::core::time::NS_PER_SECOND,
                    "fraction": 42_476.0 / (35_267.0 + 42_476.0)
                }
            }));
            continue;
        }
        // Swiftmend's effective share changed much less across Onyxia rosters
        // than the raid-wide demand factor predicts. Pool rosters in each window.
        if (boss, id) == (10184, 18562) {
            entries.push(json!({
                "spell_id": id,
                "fraction": 0.11,
                "opening": {
                    "until": 120 * crate::core::time::NS_PER_SECOND,
                    "fraction": 0.19
                }
            }));
            continue;
        }
        let class_spell = spell["class_spell"].as_str().and_then(|class_spell| {
            CLASS_SPELLS
                .iter()
                .find(|(name, _)| *name == class_spell)
                .map(|&(_, heal)| heal)
        });
        let row = find(id);
        let name = if id == 1_328_570 {
            "Holy Binding"
        } else {
            class_spell.unwrap_or(&row.name)
        };
        // Raid medians on Onyxia. For spells with an opening, this is the
        // fraction to use once that window ends.
        let encounter_share: Option<f64> = match (boss, id) {
            // Healing Touch ranks 4, 6, 7 and 8. Other ranks keep the generic estimate.
            (10184, 5188 | 6778 | 8903 | 9758) => Some(0.51),
            (10184, 774 | 1430 | 2090 | 2091 | 3627 | 8910 | 9839 | 9840 | 9841) => Some(0.61),
            (10184, 8940 | 8941 | 9750 | 9856 | 9857 | 9858) => Some(0.52),
            (10184, 1_328_622) => Some(0.80),
            (10184, 408_120 | 1_238_214 | 1_238_215) => Some(0.63),
            (10184, 19943) if player.has("holy_paladin") => Some(0.2773),
            (10184, 19940..=19943) => Some(0.3974),
            (10184, 10328 | 10329) => Some(0.3292),
            (10184, 25903) => Some(0.1313),
            _ => None,
        };
        let fraction = encounter_share
            .map(|overheal| match demand {
                // Lower-rank validation measured whole-fight shares across mixed rosters.
                Some(scale) if !lower_rank(id) => {
                    (1.0 - (1.0 - overheal) * scale).clamp(0.0, 1.0)
                }
                _ => overheal,
            })
            .or_else(|| share(name));
        if let Some(share) = fraction {
            let mut entry = json!({"spell_id": id, "fraction": share});
            let opening = match (boss, id) {
                (10184, 1_238_215) => Some(1.0 - 0.13 * demand.unwrap_or(1.0)),
                // Lower Wild Growth ranks use the same opening across rosters.
                (10184, 408_120 | 1_238_214) => Some(0.87),
                // Rank 6 Flash of Light overheals more in the first two minutes.
                (10184, 19943) if player.has("holy_paladin") => Some(0.5912),
                // Rank 9 Renew. Only the opening tick share is calibrated here.
                (10184, 10929) if holy_priest(player) => Some(0.67),
                _ => None,
            };
            if let Some(fraction) = opening {
                entry["opening"] = json!({
                    "until": 120 * crate::core::time::NS_PER_SECOND,
                    "fraction": fraction,
                });
            } else if matches!((boss, id), (10184, 774 | 8910 | 9839)) {
                // Rejuvenation ranks 1, 7 and 8 land less healing in the opening.
                // As for their later ticks, the sample pools all raid sizes.
                entry["opening"] = json!({
                    "until": 120 * crate::core::time::NS_PER_SECOND,
                    "fraction": 0.76,
                });
            }
            entries.push(entry);
        }
    }
    entries
}

/// Onyxia ranks whose shares were measured across mixed rosters, so the
/// raid-wide demand factor does not scale them.
fn lower_rank(id: i32) -> bool {
    matches!(
        id,
        774 | 1430
            | 2090
            | 2091
            | 3627
            | 8910
            | 9839
            | 9840
            | 8940
            | 8941
            | 9750
            | 9856
            | 9857
            | 5188
            | 6778
            | 8903
            | 9758
            | 408_120
            | 1_238_214
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pooled_shares_match_the_measured_heals() {
        // Healing and overhealing of each measured heal in the validation record.
        let direct: &[(f64, f64)] = &[
            (435_228.0, 16_892.0),
            (348_959.0, 18_981.0),
            (216_228.0, 15_108.0),
            (210_415.0, 21_539.0),
            (209_199.0, 11_348.0),
            (186_503.0, 10_061.0),
            (162_102.0, 1_660.0),
            (155_338.0, 9_441.0),
            (50_142.0, 803.0),
            (22_565.0, 1_484.0),
        ];
        let over_time: &[(f64, f64)] = &[(861_198.0, 138_321.0), (531_241.0, 94_367.0)];
        let group: &[(f64, f64)] = &[(112_806.0, 25_947.0), (13_888.0, 5_195.0)];
        let pooled = |rows: &[(f64, f64)]| {
            let (healing, over) = rows.iter().fold((0.0, 0.0), |(h, o), (healing, over)| {
                (h + healing, o + over)
            });
            (over / healing * 10_000.0).round() / 10_000.0
        };
        assert_eq!(pooled(direct), DIRECT);
        assert_eq!(pooled(over_time), OVER_TIME);
        assert_eq!(pooled(group), GROUP);
    }

    #[test]
    fn every_share_is_a_fraction() {
        for &(name, share) in MEASURED.iter().chain(ESTIMATED) {
            assert!((0.0..1.0).contains(&share), "{name} {share}");
        }
    }
}
