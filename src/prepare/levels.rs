//! The character a request prepares: its level and the spell ranks it has trained.
//!
//! Preparation reads both everywhere a spell's rank or amount depends on them, which is most
//! of the class code: the rank a ladder resolves to ([`super::spelldata::Ladder::highest`]) and
//! the caster level an amount scales to ([`character_level`]). They are set once per request
//! for the whole preparation ([`with_character`]), the way a rotation is compiled for its
//! current target (`rotation::with_current_target`). The engine prepares on one thread and
//! fights from the prepared document, so nothing reads them after preparation.
//!
//! A request without a level is a level 60 character, and one without a spellbook knows every
//! rank its level allows, so a level 60 request prepares exactly as it did before levels.

use std::cell::RefCell;
use std::collections::BTreeSet;

use super::spelldata::Spell;
use super::stats::{Stat, Stats};
use crate::contracts::request::Message;

/// Forever's level cap, the level every reference build plays at.
pub(crate) const MAX_LEVEL: i32 = 60;

/// The lowest level a levelling character sims at: below 10 a character has no talents and
/// almost no rotation to speak of.
pub(crate) const MIN_LEVEL: i32 = 10;

/// The classes whose preparation has been checked below level 60: every spell they register
/// is one the character has learned, or falls back to one it has. A class not listed refuses a
/// levelling character rather than prepare spells it does not know.
pub(crate) const LEVELLED_CLASSES: &[&str] = &[
    "ClassDruid",
    "ClassHunter",
    "ClassMage",
    "ClassPaladin",
    "ClassPriest",
    "ClassRogue",
    "ClassShaman",
    "ClassWarlock",
    "ClassWarrior",
];

/// Why a character of this class and level cannot be prepared, or None when it can.
pub(crate) fn level_refusal(class: &str, level: i32, has_sheet: bool) -> Option<String> {
    if level == MAX_LEVEL {
        return None;
    }
    if !(MIN_LEVEL..MAX_LEVEL).contains(&level) {
        return Some(format!("player level {level} is not supported"));
    }
    if !LEVELLED_CLASSES.contains(&class) {
        let name = class.strip_prefix("Class").unwrap_or(class);
        return Some(format!(
            "{name} is not simmed below level 60 yet (level {level})"
        ));
    }
    if !has_sheet {
        return Some(format!(
            "a level {level} character needs the character sheet the MythicSim addon 0.4.0 or later exports"
        ));
    }
    None
}

/// The lowest level a target can be: the lowest levelling character's. No dungeon boss is
/// lower, and the creatures below it follow rules of their own.
pub(crate) const MIN_TARGET_LEVEL: i32 = MIN_LEVEL;

/// The target levels the reference's tables cover for a character of `level`: its own level to
/// 3 above, so 60 to 63 at level 60.
pub(crate) fn reference_target_levels(level: i32) -> std::ops::RangeInclusive<i32> {
    level..=level + 3
}

/// The target levels a character of `level` can fight under Forever's rules: from level 10 to 5
/// above its own. Outside the reference's levels the target's tables follow the gap between the
/// two levels ([`super::level_gap`], which says why it stops at 5 above); from 10 below the
/// character every one of them has reached its floor, so a lower target changes nothing more.
pub(crate) fn target_levels(level: i32) -> std::ops::RangeInclusive<i32> {
    MIN_TARGET_LEVEL..=level + super::level_gap::MAX_LEVELS_ABOVE
}

/// The character being prepared.
#[derive(Clone, Debug, Default)]
pub(crate) struct Character {
    pub level: i32,
    /// The spell ids its spellbook holds, when the export carried them.
    pub known_spells: Option<BTreeSet<i32>>,
    /// Its character sheet, when the export carried it.
    pub sheet: Option<Sheet>,
    /// What its sheet says about the numbers the engine has for level 60 only ([`calibrate`]).
    pub calibration: Calibration,
    /// Every rank of each ladder preparation asked for that the character knows none of
    /// ([`unlearned_rank`]).
    pub unlearned: BTreeSet<i32>,
    /// For each ladder preparation resolved to a rank the character knows, its other ranks and
    /// that rank ([`rewrite_rotations`]).
    pub known_as: std::collections::BTreeMap<i32, i32>,
    /// The spells a first preparation registered for the player and did not flag unlearned,
    /// with their class spell name: what a rotation can be pointed at ([`known_rank_of_name`]).
    pub registered: std::collections::BTreeMap<i32, String>,
    /// The registered spells the rotation can press (the APL flag): a cast, never the tick or
    /// proc row another spell casts ([`known_rank_of_name`]).
    pub pressable: BTreeSet<i32>,
    /// The level a rank is learned at where the class states one in place of its row's
    /// ([`known_rank_at`]): a live hotfix that moved the rank, or a rank the store lacks.
    pub stated_levels: std::collections::BTreeMap<i32, i32>,
}

/// The attributes in the sheet's order.
const ATTRIBUTES: [Stat; 5] = [
    Stat::Strength,
    Stat::Agility,
    Stat::Stamina,
    Stat::Intellect,
    Stat::Spirit,
];

/// The part of the addon's character sheet ([`crate::contracts::request`] `CharacterSheet`)
/// levels read.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Sheet {
    /// Attributes without gear or buffs, in [`ATTRIBUTES`] order.
    pub base: [f64; 5],
    /// Attributes as the sheet shows them, gear and buffs included.
    pub attributes: [f64; 5],
    pub health: f64,
    pub mana: f64,
    pub melee_crit: f64,
    /// The lowest of the per-school spell crits: a school's own talents only raise it.
    pub spell_crit: f64,
}

impl Sheet {
    fn from_message(sheet: &Message) -> Option<Sheet> {
        let five = |name: &str| -> Option<[f64; 5]> { sheet.f64s(name).try_into().ok() };
        let spell_crit = sheet
            .f64s("spell_crit")
            .into_iter()
            .fold(f64::INFINITY, f64::min);
        Some(Sheet {
            base: five("base")?,
            attributes: five("attributes")?,
            health: sheet.f64("health"),
            mana: sheet.f64("mana"),
            melee_crit: sheet.f64("melee_crit"),
            spell_crit: if spell_crit.is_finite() {
                spell_crit
            } else {
                0.0
            },
        })
    }

    fn attribute(&self, stat: Stat) -> f64 {
        let index = ATTRIBUTES
            .iter()
            .position(|s| *s == stat)
            .expect("an attribute");
        self.attributes[index]
    }
}

/// Numbers the engine's tables hold for level 60 only, solved from a levelling character's sheet.
/// Each is None until [`calibrate`] has solved it, and preparation then uses the level 60 value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Calibration {
    pub crit_per_agility: Option<f64>,
    pub crit_per_intellect: Option<f64>,
    pub base_health: Option<f64>,
    pub base_mana: Option<f64>,
}

impl Character {
    /// The character a request's first player describes.
    pub(crate) fn from_request(request: &Message) -> Character {
        let Some(player) = request
            .message("raid")
            .and_then(|raid| raid.messages("parties").first().copied())
            .and_then(|party| party.messages("players").first().copied())
        else {
            return Character::default();
        };
        Character::from_player(player)
    }

    pub(crate) fn from_player(player: &Message) -> Character {
        let level = match player.i32("level") {
            0 => MAX_LEVEL,
            level => level,
        };
        let spells: BTreeSet<i32> = player
            .ints("known_spells")
            .into_iter()
            .filter_map(|id| i32::try_from(id).ok())
            .collect();
        Character {
            level,
            known_spells: (!spells.is_empty()).then_some(spells),
            sheet: player
                .message("character_sheet")
                .and_then(Sheet::from_message),
            calibration: Calibration::default(),
            unlearned: BTreeSet::new(),
            known_as: std::collections::BTreeMap::new(),
            registered: std::collections::BTreeMap::new(),
            pressable: BTreeSet::new(),
            stated_levels: std::collections::BTreeMap::new(),
        }
    }
}

thread_local! {
    static CURRENT: RefCell<Character> = RefCell::new(Character {
        level: MAX_LEVEL,
        ..Character::default()
    });
}

/// Runs `f` preparing `character`, and puts the previous one back after.
pub(crate) fn with_character<T>(character: Character, f: impl FnOnce() -> T) -> T {
    struct Restore(Option<Character>);
    impl Drop for Restore {
        fn drop(&mut self) {
            if let Some(previous) = self.0.take() {
                CURRENT.with(|current| *current.borrow_mut() = previous);
            }
        }
    }
    let previous = CURRENT.with(|current| current.replace(character));
    let _restore = Restore(Some(previous));
    f()
}

/// The level of the character being prepared: the caster level spell amounts scale to, the
/// attacker level of its attack tables and the level its weapon skill is capped at.
pub(crate) fn character_level() -> i32 {
    CURRENT.with(|current| current.borrow().level)
}

/// The share of a proc's chance a spell keeps for its level under Forever's rules: all of it down
/// to 12 levels under its caster, none from 32 levels under, and a straight line between.
/// Forever combat logs of level 60 mages settle the two ends for Arcane Concentration's roll at a
/// Blizzard cast: rank 6 (spell level 60) gained Clearcasting on 8.76% of casts with 5 points
/// (10%), rank 1 (spell level 20) on none.
pub(crate) fn spell_level_share(caster_level: i32, spell_level: i32) -> f64 {
    (f64::from(spell_level + 32 - caster_level) / 20.0).clamp(0.0, 1.0)
}

/// Which of a ladder's ranks the character knows, highest first wins.
///
/// With a spellbook the character knows the ranks it lists. A ladder none of whose ranks the
/// spellbook lists is known up to the character's level like every rank without a spellbook (a
/// rank whose spell level is at or below the character's level; a spell level of 0 is a row
/// without a level), unless the rank is one the trainer teaches ([`book_withholds`]): that is a
/// talent, an item's spell or a triggered effect, which the spellbook does not list.
pub(crate) fn known_rank<'a>(ranks: &[&'a Spell]) -> Option<&'a Spell> {
    let known = CURRENT.with(|current| {
        let character = current.borrow();
        if let Some(book) = &character.known_spells {
            if let Some(rank) = ranks.iter().rev().find(|rank| book.contains(&rank.id)) {
                return Some(*rank);
            }
        }
        ranks
            .iter()
            .rev()
            .find(|rank| {
                !book_withholds(&character, rank.id)
                    && learned_at(&character, rank) <= character.level
            })
            .copied()
    })?;
    if ranks.len() > 1 {
        CURRENT.with(|current| {
            let mut character = current.borrow_mut();
            if character.level != MAX_LEVEL {
                for rank in ranks {
                    if rank.id != known.id {
                        character.known_as.insert(rank.id, known.id);
                    }
                }
            }
        });
    }
    Some(known)
}

/// Which of a ladder's ranks the character knows, as [`known_rank`] reads them, with the level
/// each rank is learned at stated by the class rather than read off its row: a live hotfix moved
/// the ranks to other levels than the frozen rows state, or a rank is not in the store at all.
/// The stated levels hold for the rest of the preparation, so [`is_unlearned`] and the rotation
/// rewrite read them too. When the character knows none, the first rank stands in, noted as
/// unlearned ([`unlearned_rank`]).
pub(crate) fn known_rank_at<'a>(ranks: &[(&'a Spell, i32)]) -> Option<&'a Spell> {
    CURRENT.with(|current| {
        let mut character = current.borrow_mut();
        for (rank, level) in ranks {
            character.stated_levels.insert(rank.id, *level);
        }
    });
    let rows: Vec<&'a Spell> = ranks.iter().map(|(rank, _)| *rank).collect();
    known_rank(&rows).or_else(|| unlearned_rank(&rows))
}

/// The level the character learns a rank at: the class's stated level where it gave one
/// ([`known_rank_at`]), the row's spell level otherwise.
fn learned_at(character: &Character, rank: &Spell) -> i32 {
    character
        .stated_levels
        .get(&rank.id)
        .copied()
        .unwrap_or_else(|| i32::from(rank.spell_level))
}

/// A levelling character's rotations, naming the rank it knows wherever a rotation names
/// another rank of the same spell: the presets name the top rank, which a level 30 character
/// has not trained, in casts, aura and dot checks alike. Go's `RankAliases` does this only for
/// the ranks a spell lists.
///
/// `character` is the first preparation's: `known_as` maps the ranks of each ladder it resolved
/// to the rank it knows. A class that registers every rank as its own spell (a Druid's Wrath)
/// resolves no ladder of several ranks, so a rank it does not know maps to the highest known
/// rank of the same name ([`known_rank_of_name`]).
pub(crate) fn rewrite_rotations(request: &mut serde_json::Value, character: &Character) {
    use serde_json::Value;
    let known = |id: i32| -> Option<i32> {
        if let Some(known) = character.known_as.get(&id) {
            return Some(*known);
        }
        known_rank_of_name(id, character)
            .or_else(|| known_family_rank(id, character))
            .filter(|known| *known != id)
    };
    fn walk(value: &mut Value, known: &dyn Fn(i32) -> Option<i32>) {
        match value {
            Value::Object(map) => {
                for (key, field) in map.iter_mut() {
                    if key == "spellId" {
                        if let Some(id) = field.as_i64().and_then(|id| i32::try_from(id).ok()) {
                            if let Some(rank) = known(id) {
                                *field = Value::from(rank);
                                continue;
                            }
                        }
                    }
                    walk(field, known);
                }
            }
            Value::Array(items) => items.iter_mut().for_each(|item| walk(item, known)),
            _ => {}
        }
    }
    let Some(parties) = request
        .pointer_mut("/raid/parties")
        .and_then(Value::as_array_mut)
    else {
        return;
    };
    for party in parties {
        let Some(players) = party.get_mut("players").and_then(Value::as_array_mut) else {
            continue;
        };
        for player in players {
            if let Some(rotation) = player.get_mut("rotation") {
                walk(rotation, &known);
            }
        }
    }
}

/// For a ranked spell the character does not know, the highest rank of the same name it does
/// that the first preparation registered as the same class spell (a cast for a cast, never its
/// tick). None for an unranked spell, one it knows, or one it knows no such rank of.
fn known_rank_of_name(id: i32, character: &Character) -> Option<i32> {
    let spell = crate::prepare::spelldata::find(id);
    if spell.id == 0 || !spell.rank.starts_with("Rank ") || knows_rank(character, spell) {
        return None;
    }
    let kind = character.registered.get(&id);
    same_name_ranks(spell)
        .iter()
        .map(|id| crate::prepare::spelldata::find(*id))
        .filter(|rank| knows_rank(character, rank))
        .filter(|rank| match (kind, character.registered.get(&rank.id)) {
            (_, None) => false,
            (Some(kind), Some(other)) => kind == other,
            (None, Some(_)) => true,
        })
        // A rank the player learns is a cast: it never stands for a row nobody learns that the
        // rotation cannot press, the tick another spell casts. Blizzard's tick (1279976) is
        // named "Blizzard", "Rank 1" like the channel, so a level 20 mage that had not trained
        // Blizzard cast the tick, ready again at once, until the rotation gave up (4 Dec 2026).
        .filter(|rank| {
            !is_taught(id) || is_taught(rank.id) || character.pressable.contains(&rank.id)
        })
        .max_by_key(|rank| (rank.spell_level, rank.id))
        .map(|rank| rank.id)
}

/// Whether a player learns `spell_id`: a rank the class trainer teaches or a talent's row.
fn is_taught(spell_id: i32) -> bool {
    trainer_rank(spell_id).is_some() || crate::prepare::spelldata::ladder::is_talent_row(spell_id)
}

/// The group buffs a class casts on its raid and what a levelling caster casts instead when it
/// has not learned the group version: Arcane Brilliance is learned at 56 from a book, and a level
/// 21 mage buffs with its Arcane Intellect.
const SINGLE_TARGET_OF: [(&str, &str); 8] = [
    ("Arcane Brilliance", "Arcane Intellect"),
    ("Prayer of Fortitude", "Power Word: Fortitude"),
    ("Prayer of Spirit", "Divine Spirit"),
    ("Prayer of Shadow Protection", "Shadow Protection"),
    ("Gift of the Wild", "Mark of the Wild"),
    // A paladin below 52 has no Greater Blessing and blesses itself with the 5 min one.
    ("Greater Blessing of Might", "Blessing of Might"),
    ("Greater Blessing of Wisdom", "Blessing of Wisdom"),
    ("Greater Blessing of Kings", "Blessing of Kings"),
];

/// The rank of a buff a levelling character casts in place of `spell`, the level 60 row core's
/// buff tables name: the highest rank of the same name it knows, or of the single-target spell
/// for a group buff it has not learned. A buff it knows no rank of keeps `spell`, noted as
/// unlearned, so its aura is never made permanent. A level 60 character keeps `spell`.
///
/// A levelling character sims solo (the app's `worker/forever/levels.go`), so every such buff is
/// one the class adds for itself (`add_raid_buffs`, `add_party_buffs`).
pub(crate) fn known_buff_rank(spell: i32) -> i32 {
    let character = current();
    if character.level == MAX_LEVEL {
        return spell;
    }
    let row = crate::prepare::spelldata::find(spell);
    if row.id == 0 {
        return spell;
    }
    // Only the class's own rows: other spells share a buff's name, such as a level 45 creature
    // Faerie Fire (13752, "Rank 2") beside the druid's level 42 rank 3 (9749), which a level 46
    // druid's debuff resolved to while its rotation checked for 9749.
    let family = row.class_flags.family;
    let highest_known = |name: &str| -> Option<i32> {
        let mut ranks: Vec<&Spell> = crate::prepare::spelldata::all()
            .filter(|candidate| candidate.name == name)
            .filter(|candidate| family == 0 || candidate.class_flags.family == family)
            .filter(|candidate| knows_buff_row(&character, candidate))
            .collect();
        ranks.sort_by_key(|candidate| (candidate.spell_level, candidate.id));
        ranks.last().map(|rank| rank.id)
    };
    let single = SINGLE_TARGET_OF
        .iter()
        .find(|(group, _)| *group == row.name)
        .map(|(_, single)| *single);
    if let Some(known) = highest_known(&row.name).or_else(|| single.and_then(highest_known)) {
        return known;
    }
    CURRENT.with(|current| current.borrow_mut().unlearned.insert(spell));
    spell
}

/// Whether the character has a buff's row: a ranked row as [`knows_rank`] reads it, an unranked
/// one by its spell level alone (a spellbook lists the rank a buff casts, not every row).
fn knows_buff_row(character: &Character, row: &Spell) -> bool {
    if row.spell_level == 0 {
        return false;
    }
    if row.rank.starts_with("Rank ") {
        knows_rank(character, row)
    } else {
        i32::from(row.spell_level) <= character.level
    }
}

/// A level 60 character's base stats, `stats` from the engine's table, moved to the level of
/// the character being prepared. At 60 they stay as they are. Below it the attributes are the
/// sheet's own, base health and mana are what [`calibrate`] solved, and base attack power
/// follows the class's per-level rule: the table's level 60 base is the class's attack power per
/// level times 60, less 20 (a Warrior's 3 per level gives 160), or a constant offset for a class
/// whose base is not positive.
pub(crate) fn base_stats_at_level(stats: &mut Stats) {
    CURRENT.with(|current| {
        let character = current.borrow();
        if character.level == MAX_LEVEL {
            return;
        }
        let level = f64::from(character.level);
        if let Some(sheet) = &character.sheet {
            for (stat, value) in ATTRIBUTES.iter().zip(sheet.base) {
                stats[*stat] = value;
            }
        }
        for stat in [Stat::AttackPower, Stat::RangedAttackPower] {
            let at_60 = stats[stat];
            if at_60 > 0.0 {
                let per_level = (at_60 + 20.0) / f64::from(MAX_LEVEL);
                stats[stat] = per_level * level - 20.0;
            }
        }
        if let Some(health) = character.calibration.base_health {
            stats[Stat::Health] = health;
        }
        if let Some(mana) = character.calibration.base_mana {
            if stats[Stat::Mana] > 0.0 {
                stats[Stat::Mana] = mana;
            }
        }
    });
}

/// The client's creature auto attack dps for levels 1 to 60 (`ExpectedStat`, expansion -2,
/// content set 0, CreatureAutoAttackDps, from wago.tools' wowf tables on 9 November 2026). A
/// level 60 character's row is the last one.
const CREATURE_AUTO_ATTACK_DPS: [f64; MAX_LEVEL as usize] = [
    0.77037197351,
    1.15746355057,
    1.62908411026,
    2.25077462196,
    3.0063495636,
    4.00402402878,
    5.18357181549,
    6.024061203,
    6.90567064285,
    7.61957216263,
    8.59953212738,
    9.83585453033,
    10.71273612976,
    11.80829143524,
    12.85480499268,
    13.58711147308,
    14.5638589859,
    15.25296020508,
    16.18219947815,
    17.10286331177,
    17.74541282654,
    18.59864997864,
    19.22664260864,
    20.05244827271,
    20.82846641541,
    21.48515129089,
    22.34799003601,
    22.99615097046,
    23.8218421936,
    24.69375419617,
    25.3156375885,
    26.08427619934,
    26.73922920227,
    27.51086425781,
    28.2556438446,
    28.94437217712,
    29.85236167908,
    30.62602043152,
    31.58934211731,
    32.58558273315,
    34.14254760742,
    36.28594970703,
    38.70747375488,
    41.91373825073,
    43.99250793457,
    44.89542007446,
    46.0213508606,
    46.92918395996,
    48.02968597412,
    49.20170593262,
    50.15997314453,
    51.38513946533,
    52.36908340454,
    53.56260681152,
    54.68286895752,
    55.76281738281,
    56.9397315979,
    58.03160476685,
    59.21518325806,
    60.45291519165,
];

/// The client's creature auto attack dps at `level`, clamped to 1 to 60.
pub(crate) fn creature_auto_attack_dps(level: i32) -> f64 {
    CREATURE_AUTO_ATTACK_DPS[(level.clamp(1, MAX_LEVEL) - 1) as usize]
}

/// How a creature's auto attack dps at `level` compares with level 60's, exactly 1 at 60.
pub(crate) fn creature_dps_share(level: i32) -> f64 {
    creature_auto_attack_dps(level) / creature_auto_attack_dps(MAX_LEVEL)
}

/// Crit chance per point of agility for the character being prepared: the table's level 60
/// value, or what [`calibrate`] solved below 60.
pub(crate) fn crit_per_agility(at_60: f64) -> f64 {
    CURRENT.with(|current| {
        current
            .borrow()
            .calibration
            .crit_per_agility
            .unwrap_or(at_60)
    })
}

/// Spell crit chance per point of intellect, as [`crit_per_agility`].
pub(crate) fn crit_per_intellect(at_60: f64) -> f64 {
    CURRENT.with(|current| {
        current
            .borrow()
            .calibration
            .crit_per_intellect
            .unwrap_or(at_60)
    })
}

/// The character being prepared, for [`calibrate`]'s second pass.
pub(crate) fn current() -> Character {
    CURRENT.with(|current| current.borrow().clone())
}

/// How much of a point of base health and of base mana reaches the character's maximum: 1, or
/// more under a share of maximum health or mana (Arcane Mind's 10% of mana, a Tauren's 5% of
/// health). The first preparation measures them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Slopes {
    pub health: f64,
    pub mana: f64,
}

/// Solves the level 60 numbers from the sheet: `engine` is the player's stats as preparation
/// made them with no buffs or consumables, using `used` for the calibrated numbers.
///
/// The sheet was read with whatever buffs were up, so attribute differences are carried
/// through. With `k` crit per agility, the engine's crit `C_e` at its agility `A_e` used
/// `k_used`; the sheet's `C_s` at `A_s` is `C_e + (k - k_used) A_e + k (A_s - A_e)`, so
/// `k = (C_s - C_e + k_used A_e) / A_s`. The constant part of crit (base and gear) rides in the
/// engine's own `C_e`. Health is `health_per_stamina` per stamina above the first 20
/// (`character::health_per_stamina`, 15 under Forever's rules since 1 December 2026) and mana
/// 15 per intellect, so base health is the base used plus what the sheet has over the engine,
/// less what its extra stamina explains. A share of maximum health or mana scales what the sheet has over the
/// engine, so that difference is divided by its [`Slopes`] first: solved without it, a level 10
/// arcane mage's base mana went negative and the level 60 base stood, 1300 mana over its sheet.
pub(crate) fn calibrate(
    sheet: &Sheet,
    engine: &Stats,
    used: &Stats,
    k_agi: f64,
    k_int: f64,
    slopes: Slopes,
    health_per_stamina: f64,
) -> Calibration {
    let solve = |sheet_crit: f64, engine_crit: f64, used_k: f64, stat: Stat| -> Option<f64> {
        let sheet_stat = sheet.attribute(stat);
        if used_k <= 0.0 || sheet_stat <= 0.0 {
            return None;
        }
        let k = (sheet_crit - engine_crit + used_k * engine[stat]) / sheet_stat;
        (k > 0.0).then_some(k)
    };
    Calibration {
        crit_per_agility: solve(
            sheet.melee_crit,
            engine[Stat::PhysicalCritPercent],
            k_agi,
            Stat::Agility,
        ),
        crit_per_intellect: solve(
            sheet.spell_crit,
            engine[Stat::SpellCritPercent],
            k_int,
            Stat::Intellect,
        ),
        // A base that is not positive means the sheet and the engine disagree about more than
        // the level (an export read mid-shapeshift, a buff the engine has no row for): the
        // level 60 base stays rather than leave the character with no health or mana.
        base_health: (sheet.health > 0.0)
            .then(|| {
                used[Stat::Health] + (sheet.health - engine[Stat::Health]) / slopes.health
                    - health_per_stamina * (sheet.attribute(Stat::Stamina) - engine[Stat::Stamina])
            })
            .filter(|health| *health > 0.0),
        base_mana: (sheet.mana > 0.0 && used[Stat::Mana] > 0.0)
            .then(|| {
                used[Stat::Mana] + (sheet.mana - engine[Stat::Mana]) / slopes.mana
                    - 15.0 * (sheet.attribute(Stat::Intellect) - engine[Stat::Intellect])
            })
            .filter(|mana| *mana > 0.0),
    }
}

/// A ladder the character knows no rank of: its first rank, so the class code that registers it
/// still has a school, a label and effects to read, with every rank noted as unlearned. The
/// export then leaves the spell out of the rotation and the major cooldowns
/// (`SpellFlagUnlearned`), and an aura from it is never made permanent, so the character never
/// casts or wears what it has not trained.
pub(crate) fn unlearned_rank<'a>(ranks: &[&'a Spell]) -> Option<&'a Spell> {
    let first = ranks.first().copied()?;
    CURRENT.with(|current| {
        current
            .borrow_mut()
            .unlearned
            .extend(ranks.iter().map(|rank| rank.id));
    });
    Some(first)
}

/// Whether the character has not trained `spell_id`: a rank of a ladder it knows none of, or a
/// ranked spell above its level or missing from its spellbook, which a class that registers
/// every rank of a spell (Arcane Missiles, Wrath) registers all the same.
pub(crate) fn is_unlearned(spell_id: i32) -> bool {
    // A talent is registered only with points in it, so it is known at any level.
    if spell_id == 0 || crate::prepare::spelldata::ladder::is_talent_row(spell_id) {
        return false;
    }
    CURRENT.with(|current| {
        let character = current.borrow();
        if character.unlearned.contains(&spell_id) {
            return true;
        }
        if character.level == MAX_LEVEL {
            return false;
        }
        if book_withholds(&character, spell_id) {
            return true;
        }
        let row = crate::prepare::spelldata::find(spell_id);
        row.id != 0 && row.rank.starts_with("Rank ") && !knows_rank(&character, row)
    })
}

/// [`is_unlearned`] for a registered spell that a rotation can also name by other ranks
/// (`rank_aliases`): a spell the spellbook withholds is known all the same when the book lists
/// one of those. A level 30 rogue has trained Shank rank 1 (1329283), which the engine registers
/// as rank 2 (1329549) with rank 1 as an alias. A spell unlearned by its level or its ladder stays
/// unlearned: an alias is a lower rank, not the registered one.
pub(crate) fn is_unlearned_with_aliases(spell_id: i32, aliases: &[i32]) -> bool {
    if !is_unlearned(spell_id) {
        return false;
    }
    CURRENT.with(|current| {
        let character = current.borrow();
        let row = crate::prepare::spelldata::find(spell_id);
        let ranked = row.id != 0 && row.rank.starts_with("Rank ");
        if character.unlearned.contains(&spell_id) || ranked {
            return true;
        }
        !character
            .known_spells
            .as_ref()
            .is_some_and(|book| aliases.iter().any(|alias| book.contains(alias)))
    })
}

/// Notes that a rotation naming `from` casts `to`, a rank the character knows
/// ([`rewrite_rotations`]), where class code pairs ranks no ladder resolves (Holy Shock's heal
/// follows the rank cast).
pub(crate) fn note_known_as(from: i32, to: i32) {
    CURRENT.with(|current| {
        let mut character = current.borrow_mut();
        if character.level != MAX_LEVEL && from != to {
            character.known_as.insert(from, to);
        }
    });
}

/// Notes `spell_id` as unlearned: a row that follows another spell's rank (Holy Shock's heal
/// follows the rank cast) and that no spellbook lists.
pub(crate) fn mark_unlearned(spell_id: i32) {
    CURRENT.with(|current| {
        let mut character = current.borrow_mut();
        if character.level != MAX_LEVEL {
            character.unlearned.insert(spell_id);
        }
    });
}

/// Whether the character's spellbook leaves out a spell the class trainer teaches
/// (`data/forever-trainer-spells.jsonl`, `tools/forever_trainer_spells.py`): a levelling
/// character with a spellbook that does not list the rank has not trained it, whatever the rank's
/// level row says. Shadowfiend's row (401977) reads level 1 and Shank's rank 2 (1329549) has none
/// in the store, and levelling characters that had trained neither cast both (18 Nov 2026). A
/// talent is never withheld: a class registers it only with points in it. Without a spellbook,
/// and at level 60, nothing is.
fn book_withholds(character: &Character, spell_id: i32) -> bool {
    if character.level == MAX_LEVEL {
        return false;
    }
    let Some(book) = &character.known_spells else {
        return false;
    };
    !book.contains(&spell_id)
        && trainer_rank(spell_id).is_some()
        && !crate::prepare::spelldata::ladder::is_talent_row(spell_id)
}

/// A trainer-taught rank: its family (the spell's first rank) and its level.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TrainerRank {
    family: i32,
    level: i32,
}

fn trainer_ranks() -> &'static std::collections::HashMap<i32, TrainerRank> {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static RANKS: OnceLock<HashMap<i32, TrainerRank>> = OnceLock::new();
    RANKS.get_or_init(|| {
        let table = &crate::data::TRAINER_SPELLS;
        table
            .keys()
            .filter_map(|id| {
                let row: serde_json::Value =
                    serde_json::from_str(table.row(id)?).unwrap_or_else(|err| {
                        panic!("data/forever-trainer-spells.jsonl row {id}: {err}")
                    });
                let field = |name: &str| i32::try_from(row[name].as_i64()?).ok();
                Some((
                    i32::try_from(id).ok()?,
                    TrainerRank {
                        family: field("family")?,
                        level: field("level")?,
                    },
                ))
            })
            .collect()
    })
}

fn trainer_rank(spell_id: i32) -> Option<TrainerRank> {
    trainer_ranks().get(&spell_id).copied()
}

/// For a trainer rank the spellbook withholds, the highest rank of the same family it lists that
/// the first preparation registered as the same class spell: a rotation that names Holy Shock
/// rank 4 (20930) casts the rank 3 (20929) a level 50 paladin has trained. Holy Shock registers
/// each rank as its own spell from a hand-written table, so no ladder or store row maps them.
fn known_family_rank(id: i32, character: &Character) -> Option<i32> {
    if !book_withholds(character, id) {
        return None;
    }
    let family = trainer_rank(id)?.family;
    let book = character.known_spells.as_ref()?;
    let kind = character.registered.get(&id);
    trainer_ranks()
        .iter()
        .filter(|(rank, trainer)| trainer.family == family && book.contains(rank))
        .filter(|(rank, _)| match (kind, character.registered.get(rank)) {
            (_, None) => false,
            (Some(kind), Some(other)) => kind == other,
            (None, Some(_)) => true,
        })
        .max_by_key(|(rank, trainer)| (trainer.level, **rank))
        .map(|(rank, _)| *rank)
}

/// Whether the character has trained an unranked spell such as a conjure: in its spellbook, or
/// without one at or below its level. Every spell is known at level 60.
pub(crate) fn knows_spell(spell_id: i32) -> bool {
    CURRENT.with(|current| {
        let character = current.borrow();
        if character.level == MAX_LEVEL {
            return true;
        }
        if let Some(book) = &character.known_spells {
            return book.contains(&spell_id);
        }
        i32::from(crate::prepare::spelldata::find(spell_id).spell_level) <= character.level
    })
}

/// Whether the character's spellbook lists `spell_id`; false without a spellbook.
pub(crate) fn spellbook_lists(spell_id: i32) -> bool {
    CURRENT.with(|current| {
        current
            .borrow()
            .known_spells
            .as_ref()
            .is_some_and(|book| book.contains(&spell_id))
    })
}

/// Whether the character knows this rank: in its spellbook, or without one at or below its
/// level. A spellbook that lists no rank of the spell says nothing about it (a talent or a
/// triggered row), and the level decides.
fn knows_rank(character: &Character, rank: &Spell) -> bool {
    if let Some(book) = &character.known_spells {
        if book.contains(&rank.id) {
            return true;
        }
        if same_name_ranks(rank).iter().any(|id| book.contains(id)) {
            return false;
        }
    }
    !book_withholds(character, rank.id) && learned_at(character, rank) <= character.level
}

/// Every ranked row with this rank's name.
fn same_name_ranks(rank: &Spell) -> &'static [i32] {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static RANKS: OnceLock<HashMap<String, Vec<i32>>> = OnceLock::new();
    let ranks = RANKS.get_or_init(|| {
        let mut ranks: HashMap<String, Vec<i32>> = HashMap::new();
        for row in crate::prepare::spelldata::all() {
            if row.rank.starts_with("Rank ") {
                ranks.entry(row.name.clone()).or_default().push(row.id);
            }
        }
        ranks
    });
    ranks.get(&rank.name).map_or(&[], Vec::as_slice)
}

#[cfg(test)]
mod tests {
    /// A character fights a target from level 10 to 5 above its own under Forever's rules; the
    /// reference's tables cover its own level to 3 above.
    #[test]
    fn target_levels_run_from_ten_to_five_above() {
        for (level, lowest, highest) in [(60, 10, 65), (30, 10, 35), (10, 10, 15)] {
            let levels = super::target_levels(level);
            assert_eq!((*levels.start(), *levels.end()), (lowest, highest));
            assert!(!levels.contains(&(highest + 1)));
            assert!(!levels.contains(&9));
            let reference = super::reference_target_levels(level);
            assert_eq!((*reference.start(), *reference.end()), (level, level + 3));
        }
    }

    use super::*;
    use crate::prepare::spelldata::Ladder;

    // Frostbolt ranks 1 to 3: spell levels 4, 8 and 14.
    fn frostbolt() -> Ladder {
        Ladder::ranked(&[116, 205, 837])
    }

    #[test]
    fn a_request_without_a_level_is_level_60() {
        assert_eq!(character_level(), MAX_LEVEL);
        assert_eq!(frostbolt().highest().id, 837);
    }

    #[test]
    fn a_rank_is_known_from_its_spell_level() {
        let at = |level| {
            let character = Character {
                level,
                ..Character::default()
            };
            with_character(character, || frostbolt().highest().id)
        };
        assert_eq!(at(4), 116);
        assert_eq!(at(13), 205);
        assert_eq!(at(14), 837);
        let below = Character {
            level: 3,
            ..Character::default()
        };
        assert_eq!(
            with_character(below, || {
                let rank = frostbolt().highest().id;
                (rank, is_unlearned(116), is_unlearned(837))
            }),
            (116, true, true),
            "below the first rank the first stands in, unlearned"
        );
        assert!(!is_unlearned(116), "the next character starts clean");
        assert_eq!(character_level(), MAX_LEVEL, "the level goes back after");
    }

    #[test]
    fn the_spellbook_names_the_trained_rank() {
        let character = Character {
            level: 20,
            known_spells: Some([116, 205].into_iter().collect()),
            ..Character::default()
        };
        assert_eq!(with_character(character, || frostbolt().highest().id), 205);
    }

    #[test]
    fn a_ladder_the_spellbook_does_not_list_follows_the_level() {
        // Judgement of Righteousness ranks 2 to 4 (levels 10, 18 and 26) are triggered by the
        // Seal, which the trainer teaches; no spellbook lists them.
        let judgement = Ladder::ranked(&[20280, 20281, 20282]);
        let character = Character {
            level: 20,
            known_spells: Some([133].into_iter().collect()),
            ..Character::default()
        };
        assert_eq!(with_character(character, || judgement.highest().id), 20281);
    }

    /// The trainer teaches Frostbolt, so a spellbook without any rank of it is the word: the
    /// character has not trained it, whatever its level allows (18 Nov 2026).
    #[test]
    fn a_trainer_spell_the_spellbook_leaves_out_is_unlearned() {
        let character = Character {
            level: 20,
            known_spells: Some([133].into_iter().collect()),
            ..Character::default()
        };
        assert_eq!(
            with_character(character, || {
                let rank = frostbolt().highest().id;
                (
                    rank,
                    is_unlearned(116),
                    is_unlearned(837),
                    is_unlearned(133),
                )
            }),
            (116, true, true, false)
        );
        // Shadowfiend's row reads level 1; a level 38 priest whose book lacks it has not trained
        // it, and one whose book lists it has.
        let shadowfiend = Ladder::ranked(&[401977]);
        let without = Character {
            level: 38,
            known_spells: Some([585].into_iter().collect()),
            ..Character::default()
        };
        assert!(with_character(without, || {
            shadowfiend.highest();
            is_unlearned(401977)
        }));
        let with = Character {
            level: 38,
            known_spells: Some([585, 401977].into_iter().collect()),
            ..Character::default()
        };
        assert!(!with_character(with, || is_unlearned(401977)));
        // Without a spellbook the level decides, as before.
        let no_book = Character {
            level: 38,
            ..Character::default()
        };
        assert!(!with_character(no_book, || is_unlearned(401977)));
    }

    /// Shank's rank 2 (1329549, not in the store) is what the engine registers; a book that lists
    /// rank 1 (1329283) knows it through the alias, one that lists neither does not.
    #[test]
    fn a_trainer_rank_known_through_its_alias() {
        let at = |book: &[i32]| {
            let character = Character {
                level: 30,
                known_spells: Some(book.iter().copied().collect()),
                ..Character::default()
            };
            with_character(character, || {
                is_unlearned_with_aliases(1_329_549, &[1_329_283])
            })
        };
        assert!(!at(&[1752, 1_329_283]));
        assert!(at(&[1752]));
    }

    /// A share of maximum mana (Arcane Mind) scales the base too: with the engine's mana 1.1
    /// times base plus intellect's, the solve still lands on the sheet's base.
    #[test]
    fn a_share_of_maximum_mana_is_solved_through() {
        let from_intellect = 15.0 * 100.0;
        let mut used = Stats::default();
        used[Stat::Mana] = 1000.0;
        used[Stat::Health] = 1000.0;
        let mut engine = Stats::default();
        engine[Stat::Intellect] = 100.0;
        engine[Stat::Stamina] = 50.0;
        engine[Stat::Mana] = 1.1 * (1000.0 + from_intellect);
        engine[Stat::Health] = 1.05 * (1000.0 + 500.0);
        let sheet = Sheet {
            attributes: [0.0, 0.0, 50.0, 100.0, 0.0],
            mana: 1.1 * (300.0 + from_intellect),
            health: 1.05 * (400.0 + 500.0),
            ..Sheet::default()
        };
        let slopes = Slopes {
            health: 1.05,
            mana: 1.1,
        };
        let solved = calibrate(&sheet, &engine, &used, 0.0, 0.0, slopes, 10.0);
        assert!(
            (solved.base_mana.unwrap() - 300.0).abs() < 1e-9,
            "{solved:?}"
        );
        assert!(
            (solved.base_health.unwrap() - 400.0).abs() < 1e-9,
            "{solved:?}"
        );
        // Without the share the solve comes out 70 short of the sheet's base.
        let unscaled = calibrate(
            &sheet,
            &engine,
            &used,
            0.0,
            0.0,
            Slopes {
                health: 1.0,
                mana: 1.0,
            },
            10.0,
        );
        assert!(
            (unscaled.base_mana.unwrap() - 230.0).abs() < 1e-9,
            "{unscaled:?}"
        );
    }
}
