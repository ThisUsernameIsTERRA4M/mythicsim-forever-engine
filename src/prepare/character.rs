//! Go sim/core/character.go: a player built from its request, with equipment, base stats,
//! build phases and major cooldowns.

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::contracts::prepared_v2::ActionId;
use crate::contracts::request::Message;

use super::items::{self, Equipment};
use super::levels::character_level;
use super::sim::{
    AuraConfig, AuraId, BuildPhase, Duration, Rules, Sim, SpellId, TimerId, Unit, UnitId, UnitType,
    MILLISECOND,
};
use super::stats::{PseudoStats, Stat, Stats};
use super::Refusal;

/// The spell category of Forever's conjured items: mana gems, healthstones, Demonic and Dark
/// Rune and Thistle Tea all share its 2 minute cooldown (client 1.60.1.70532, ItemEffect).
pub(crate) const CONJURED_CATEGORY: i32 = 1153;

/// Go constants from constants.go and base_stats_auto_gen.go.
pub(crate) mod constants {
    pub const EXPERTISE_RATING_PER_EXPERTISE_PERCENT: f64 = 10.0;
    pub const DEFENSE_RATING_PER_DEFENSE_LEVEL: f64 = 1.0;
    pub const DODGE_RATING_PER_DODGE_PERCENT: f64 = 12.0;
    pub const PARRY_RATING_PER_PARRY_PERCENT: f64 = 15.0;
    pub const BLOCK_RATING_PER_BLOCK_PERCENT: f64 = 5.0;
    pub const PHYSICAL_HIT_RATING_PER_HIT_PERCENT: f64 = 10.0;
    pub const SPELL_HIT_RATING_PER_HIT_PERCENT: f64 = 10.0;
    pub const PHYSICAL_CRIT_RATING_PER_CRIT_PERCENT: f64 = 14.0;
    pub const SPELL_CRIT_RATING_PER_CRIT_PERCENT: f64 = 14.0;
    pub const MISS_DODGE_PARRY_BLOCK_CRIT_CHANCE_PER_DEFENSE: f64 = 0.04;
    pub const DEFENSE_RATING_PER_AVOIDANCE_PERCENT: f64 =
        DEFENSE_RATING_PER_DEFENSE_LEVEL / MISS_DODGE_PARRY_BLOCK_CRIT_CHANCE_PER_DEFENSE;
    pub const MAX_MELEE_RANGE: f64 = 5.0;
    /// Go `MinRangedRange`, from the target's center like every distance here: the client's
    /// 8 yards count from the hitbox edges, and logged shots stop about 10.5 yards from a mob's
    /// center (fork patch 190, Arc's logs).
    pub const MIN_RANGED_RANGE: f64 = 10.5;
    pub const DEFAULT_ATTACK_POWER_PER_DPS: f64 = 14.0;
}

/// Go `MajorCooldown` as registered: the spell, priority, type and timings.
#[derive(Clone, Debug)]
pub(crate) struct MajorCooldown {
    pub spell: SpellId,
    pub priority: i32,
    /// Go `CooldownType` bits.
    pub cooldown_type: u32,
    pub allow_spell_queueing: bool,
    pub timings: Vec<Duration>,
}

/// Go `CooldownType` bits.
pub(crate) mod cooldown_type {
    pub const UNKNOWN: u32 = 0;
    pub const MANA: u32 = 1 << 0;
    pub const DPS: u32 = 1 << 1;
    pub const EXPLOSIVE: u32 = 1 << 2;
    pub const SURVIVAL: u32 = 1 << 3;
    pub const NAMES: [&str; 4] = [
        "CooldownTypeMana",
        "CooldownTypeDPS",
        "CooldownTypeExplosive",
        "CooldownTypeSurvival",
    ];
}

/// The character half of a player unit.
#[derive(Clone)]
pub(crate) struct Character {
    pub name: String,
    pub race: String,
    pub class: String,
    pub disable_racials: bool,
    pub equipment: Equipment,
    pub consumables: Message,
    pub base_stats: Stats,
    pub bonus_stats: Stats,
    pub professions: [String; 2],
    pub item_stat_multipliers: BTreeMap<usize, f64>,
    pub cached_equip_stats: Stats,
    pub equip_stats_applied: bool,
    pub equip_cache_valid: bool,
    pub cooldown_configs: Vec<Message>,
    pub hp_percent_for_defensives: f64,
    pub initial_major_cooldowns: Vec<MajorCooldown>,
    /// Go `Character.ItemProcBuffs`: the stat buffs of proc items and enchants, in the order
    /// `AddStatProcBuff` registered them.
    pub item_proc_buffs: Vec<super::aura_helpers::StatBuffAura>,
    /// Go `MajorCooldown.BuffAura` of each major cooldown that has one, by its spell.
    pub cooldown_buff_auras: Vec<(SpellId, super::aura_helpers::StatBuffAura)>,
    pub party_index: i32,
    pub spirit_regen_base: f64,
    pub spirit_regen_per_spirit: f64,
    /// Forever's rule: a quarter of each of the first 50 Spirit a second, and
    /// [`Self::spirit_regen_base`] plus [`Self::spirit_regen_per_spirit`] of Spirit above that.
    pub spirit_regen_quarter_below_50: bool,
    pub rotation_transformations: usize,
    pub player: Message,
    /// Spells registered through `OnSpellRegistered`.
    pub spell_registration_handlers: Vec<super::spell::SpellRegisteredHandler>,
    /// Go `HardcastAvoidanceAura`: the tank's "Reduced avoidance" aura, which `Finalize`
    /// registers for a unit a target swings at.
    pub hardcast_avoidance_aura: Option<AuraId>,
    /// Go `ItemSwap`, when the request swaps items.
    pub item_swap: Option<super::item_swap::ItemSwap>,
    /// The flat weapon damage of the stones on the main hand and the off hand, which stays on
    /// whatever weapon an item swap puts in that hand.
    pub imbue_flat_weapon_damage: [f64; 2],
}

/// Go `UnitLevelFloat64`.
pub(crate) fn unit_level_f64(
    level: i32,
    minus2: f64,
    plus0: f64,
    plus1: f64,
    plus2: f64,
    plus3: f64,
) -> f64 {
    use super::levels::character_level;
    if level == character_level() - 2 {
        minus2
    } else if level == character_level() {
        plus0
    } else if level == character_level() + 1 {
        plus1
    } else if level == character_level() + 2 {
        plus2
    } else {
        plus3
    }
}

/// Go `RatingConversions` and `AddRatingConversions`.
pub(crate) fn add_rating_conversions(sim: &mut Sim, unit: UnitId) {
    use constants::*;
    let conversions: [(Stat, Stat, f64, f64); 12] = [
        (
            Stat::MeleeHitRating,
            Stat::PhysicalHitPercent,
            PHYSICAL_HIT_RATING_PER_HIT_PERCENT,
            0.0,
        ),
        (
            Stat::SpellHitRating,
            Stat::SpellHitPercent,
            SPELL_HIT_RATING_PER_HIT_PERCENT,
            0.0,
        ),
        (
            Stat::MeleeCritRating,
            Stat::PhysicalCritPercent,
            PHYSICAL_CRIT_RATING_PER_CRIT_PERCENT,
            0.0,
        ),
        (
            Stat::SpellCritRating,
            Stat::SpellCritPercent,
            SPELL_CRIT_RATING_PER_CRIT_PERCENT,
            0.0,
        ),
        (
            Stat::ExpertiseRating,
            Stat::ExpertisePercent,
            EXPERTISE_RATING_PER_EXPERTISE_PERCENT,
            0.0,
        ),
        (
            Stat::DodgeRating,
            Stat::DodgePercent,
            DODGE_RATING_PER_DODGE_PERCENT,
            0.0,
        ),
        (
            Stat::ParryRating,
            Stat::ParryPercent,
            PARRY_RATING_PER_PARRY_PERCENT,
            0.0,
        ),
        (
            Stat::BlockRating,
            Stat::BlockPercent,
            BLOCK_RATING_PER_BLOCK_PERCENT,
            0.0,
        ),
        (
            Stat::DefenseRating,
            Stat::ReducedCritTakenPercent,
            DEFENSE_RATING_PER_AVOIDANCE_PERCENT,
            DEFENSE_RATING_PER_DEFENSE_LEVEL,
        ),
        (
            Stat::DefenseRating,
            Stat::DodgePercent,
            DEFENSE_RATING_PER_AVOIDANCE_PERCENT,
            0.0,
        ),
        (
            Stat::DefenseRating,
            Stat::ParryPercent,
            DEFENSE_RATING_PER_AVOIDANCE_PERCENT,
            0.0,
        ),
        (
            Stat::DefenseRating,
            Stat::BlockPercent,
            DEFENSE_RATING_PER_AVOIDANCE_PERCENT,
            0.0,
        ),
    ];
    let sdm = &mut sim.unit_mut(unit).sdm;
    for (rating, percent, per_percent, step) in conversions {
        if step != 0.0 {
            sdm.add_floored_stat_dependency(rating, percent, step, 1.0 / per_percent);
        } else {
            sdm.add_stat_dependency(rating, percent, 1.0 / per_percent);
        }
    }
}

/// The health each point of Stamina above the first 20 gives the reference's characters and
/// every pet.
pub(crate) const REFERENCE_HEALTH_PER_STAMINA: f64 = 10.0;

/// The health each point of a player's Stamina above the first 20 gives. Blizzard's WoW Forever
/// hotfixes of 1 December 2026: "Stamina now provides 15 health per point (was 10 health per
/// point) of Stamina above 20 points of Stamina", for every class and in every content. The
/// reference keeps 10.
pub(crate) fn health_per_stamina(rules: Rules) -> f64 {
    match rules {
        Rules::Forever => 15.0,
        Rules::GoReference => REFERENCE_HEALTH_PER_STAMINA,
    }
}

/// Go `Character.addUniversalStatDependencies`, with `per_stamina` health for each point of
/// Stamina above the first 20 ([`health_per_stamina`]).
pub(crate) fn add_character_universal_stat_dependencies(
    sim: &mut Sim,
    unit: UnitId,
    per_stamina: f64,
) {
    add_rating_conversions(sim, unit);
    sim.add_stat(unit, Stat::Health, 20.0 - per_stamina * 20.0);
    let sdm = &mut sim.unit_mut(unit).sdm;
    sdm.add_stat_dependency(Stat::Stamina, Stat::Health, per_stamina);
    sdm.add_stat_dependency(Stat::Agility, Stat::Armor, 2.0);
}

/// What Forever's rules add to the table's Skyborne attributes (Strength, Agility, Stamina,
/// Intellect, Spirit). The table gives both Skyborne races one offset from a Human of the same
/// class (Strength -1, Agility +1, Stamina -1, Intellect +1, Spirit 0); the level 1 naked
/// character sheets of 6 November 2026 show each race with its own: High Order Strength -3,
/// Agility +4, Stamina -1, Intellect +4, Spirit -3, and Windshaper Strength -4, Agility +3,
/// Stamina 0, Intellect -1, Spirit +3.
const FOREVER_RACE_ATTRIBUTE_CORRECTIONS: [(&str, [f64; 5]); 2] = [
    ("RaceHighOrderSkyborne", [-2.0, 3.0, 0.0, 3.0, -3.0]),
    ("RaceWindshaperSkyborne", [-3.0, 2.0, 1.0, -2.0, 3.0]),
];

/// Go `BaseStats[{race, class}]`, at the level of the character being prepared. Under Forever's
/// rules a Skyborne character's attributes take its race's own offset
/// ([`FOREVER_RACE_ATTRIBUTE_CORRECTIONS`]); a levelling character's sheet still replaces them.
pub(crate) fn base_stats(class: &str, race: &str, rules: Rules) -> Option<Stats> {
    let values = crate::data::tables::tables()
        .base_stats
        .get(class)?
        .get(race)?;
    let mut out = Stats::default();
    for (name, value) in values {
        out[Stat::by_name(name).expect("a Go stat name")] = *value;
    }
    if rules == Rules::Forever {
        if let Some((_, correction)) = FOREVER_RACE_ATTRIBUTE_CORRECTIONS
            .iter()
            .find(|(name, _)| *name == race)
        {
            let attributes = [
                Stat::Strength,
                Stat::Agility,
                Stat::Stamina,
                Stat::Intellect,
                Stat::Spirit,
            ];
            for (stat, value) in attributes.into_iter().zip(correction) {
                out[stat] += value;
            }
        }
    }
    super::levels::base_stats_at_level(&mut out);
    Some(out)
}

impl Character {
    /// Mana a second the character's Spirit gives (mana.go `SpiritManaRegenPerSecond`). Under
    /// Forever's rules a quarter of each Spirit up to 50, and 6.25 and an eighth of Spirit above,
    /// from Blizzard's Profile API `mana_regen` on Forever characters of every mana class.
    pub(crate) fn spirit_regen(&self, spirit: f64) -> f64 {
        if self.spirit_regen_quarter_below_50 && spirit < 50.0 {
            spirit / 4.0
        } else {
            spirit.mul_add(self.spirit_regen_per_spirit, self.spirit_regen_base)
        }
    }
}

impl Sim {
    pub(crate) fn character(&self, unit: UnitId) -> &Character {
        self.unit(unit).character.as_deref().expect("a player unit")
    }

    pub(crate) fn character_mut(&mut self, unit: UnitId) -> &mut Character {
        self.unit_mut(unit)
            .character
            .as_deref_mut()
            .expect("a player unit")
    }

    pub(crate) fn has_profession(&self, unit: UnitId, profession: &str) -> bool {
        self.character(unit)
            .professions
            .iter()
            .any(|p| p == profession)
    }

    /// Go `NewCharacter`.
    pub(crate) fn new_character(
        &mut self,
        party_index: i32,
        player_index: i32,
        player: &Message,
        area_types: &[String],
    ) -> Result<UnitId, Refusal> {
        if player.has("database") {
            return Err(Refusal::new(
                "request",
                "a player database is unsupported".to_string(),
            ));
        }
        let index = party_index * 5 + player_index;
        let name = player.str("name").to_string();
        let mut unit = Unit::new(UnitType::Player, format!("{} (#{})", name, index + 1));
        unit.index = index;
        unit.level = character_level();
        unit.reaction_time = Duration::from(player.i32("reaction_time_ms").max(10)) * MILLISECOND;
        unit.channel_clip_delay =
            (Duration::from(player.i32("channel_clip_delay_ms")) * MILLISECOND).max(0);
        unit.start_distance_from_target = player.f64("distance_from_target");
        unit.distance_from_target = player.f64("distance_from_target");
        let race = player.enum_name("race");
        let class = player.enum_name("class");
        let equipment = items::equipment(player.message("equipment"), area_types, self.rules)?;
        let base_stats = base_stats(&class, &race, self.rules)
            .ok_or_else(|| Refusal::new("race", format!("no base stats for {race} {class}")))?;
        unit.character = Some(Box::new(Character {
            name,
            race,
            class,
            disable_racials: player.bool("disable_racials"),
            equipment,
            consumables: player
                .message("consumables")
                .cloned()
                .unwrap_or_else(|| Message::empty("proto.ConsumesSpec")),
            base_stats,
            bonus_stats: Stats::default(),
            professions: [
                player.enum_name("profession1"),
                player.enum_name("profession2"),
            ],
            item_stat_multipliers: BTreeMap::new(),
            cached_equip_stats: Stats::default(),
            equip_stats_applied: false,
            equip_cache_valid: false,
            cooldown_configs: Vec::new(),
            hp_percent_for_defensives: 0.0,
            initial_major_cooldowns: Vec::new(),
            item_proc_buffs: Vec::new(),
            cooldown_buff_auras: Vec::new(),
            party_index: player_index,
            spirit_regen_base: 0.0,
            spirit_regen_per_spirit: 0.0,
            spirit_regen_quarter_below_50: false,
            rotation_transformations: 0,
            player: player.clone(),
            spell_registration_handlers: Vec::new(),
            hardcast_avoidance_aura: None,
            item_swap: None,
            imbue_flat_weapon_damage: [0.0; 2],
        }));
        let id = self.add_unit(unit);
        if let Some(cooldowns) = player.message("cooldowns") {
            let character = self.character_mut(id);
            character.hp_percent_for_defensives = cooldowns.f64("hp_percent_for_defensives");
            character.cooldown_configs = cooldowns
                .messages("cooldowns")
                .into_iter()
                .filter(|config| config.has("id"))
                .cloned()
                .collect();
        }
        let gcd = self.new_timer(id);
        let rotation = self.new_timer(id);
        self.unit_mut(id).gcd = Some(gcd);
        self.unit_mut(id).rotation_timer = Some(rotation);

        self.add_stats(id, &base_stats);
        add_character_universal_stat_dependencies(self, id, health_per_stamina(self.rules));

        if let Some(bonus) = player.message("bonus_stats") {
            // Go: a stats array makes the bonus FromUnitStatsProto, stats and percent pseudo stats.
            if bonus.has("stats") {
                let stats = Stats::from_proto_array(&bonus.f64s("stats"))
                    .add(&items::stats_from_pseudo_stats(&bonus.f64s("pseudo_stats")));
                self.character_mut(id).bonus_stats = stats;
            }
            // Go sets weapon damage and school hit from the pseudo stats; zeros, which the UI
            // sends by default, change nothing. The weapon damage is `BonusMHDps`, `BonusOHDps`
            // and `BonusRangedDps`, which each weapon adds times its speed to both ends of its
            // damage (`Weapon::from_item`): stat weights move them to weigh a point of weapon
            // DPS. The rest stay unsupported.
            let pseudo = bonus.f64s("pseudo_stats");
            let weapon_dps = |name: &str| {
                let index = crate::contracts::request::enum_number("proto.PseudoStat", name)
                    .unwrap_or_else(|| panic!("proto.PseudoStat has no {name}"))
                    as usize;
                (index, pseudo.get(index).copied().unwrap_or(0.0))
            };
            let (main_hand, bonus_mh_dps) = weapon_dps("PseudoStatMainHandDps");
            let (off_hand, bonus_oh_dps) = weapon_dps("PseudoStatOffHandDps");
            let (ranged, bonus_ranged_dps) = weapon_dps("PseudoStatRangedDps");
            let unsupported = pseudo.iter().enumerate().any(|(index, value)| {
                *value != 0.0 && ![main_hand, off_hand, ranged].contains(&index)
            });
            if unsupported
                || [bonus_mh_dps, bonus_oh_dps, bonus_ranged_dps]
                    .iter()
                    .any(|v| !v.is_finite())
            {
                return Err(Refusal::new(
                    "bonus_stats",
                    "bonus pseudo stats other than weapon DPS are unsupported".to_string(),
                ));
            }
            let stats = &mut self.unit_mut(id).pseudo_stats;
            stats.bonus_mh_dps += bonus_mh_dps;
            stats.bonus_oh_dps += bonus_oh_dps;
            stats.bonus_ranged_dps += bonus_ranged_dps;
        }
        let off_hand_is_shield = {
            let character = self.character(id);
            let off_hand = &character.equipment[items::slot::OFF_HAND];
            !off_hand.is_empty() && off_hand.weapon_type == "WeaponTypeShield"
        };
        if off_hand_is_shield {
            self.unit_mut(id).pseudo_stats.can_block = true;
        }
        self.unit_mut(id).pseudo_stats.in_front_of_target = player.bool("in_front_of_target");
        if player.bool("enable_item_swap") {
            if let Some(item_swap) = player.message("item_swap") {
                self.enable_item_swap(id, item_swap, area_types)?;
            }
        }
        let cached = self.compute_equip_stats(id);
        let character = self.character_mut(id);
        character.cached_equip_stats = cached;
        character.equip_cache_valid = true;
        if player.enum_number("weapon_type_override") != 0 {
            return Err(Refusal::new(
                "weapon_type_override",
                "weapon type overrides are unsupported".to_string(),
            ));
        }
        self.update_weapon_skills(id);
        Ok(id)
    }

    fn compute_equip_stats(&self, unit: UnitId) -> Stats {
        let character = self.character(unit);
        items::equipment_stats(&character.equipment).add(&character.bonus_stats)
    }

    /// Go `updateCachedEquipStats`.
    fn update_cached_equip_stats(&mut self, unit: UnitId) {
        if !self.character(unit).equip_cache_valid {
            let cached = self.compute_equip_stats(unit);
            let character = self.character_mut(unit);
            character.cached_equip_stats = cached;
            character.equip_cache_valid = true;
        }
    }

    /// Go `EquipStats`.
    pub(crate) fn equip_stats(&mut self, unit: UnitId) -> Stats {
        self.update_cached_equip_stats(unit);
        let character = self.character(unit);
        let mut out = character.cached_equip_stats;
        for (stat, multiplier) in &character.item_stat_multipliers {
            out.0[*stat] *= multiplier;
        }
        out
    }

    fn apply_equip_scaling_internal(&mut self, unit: UnitId, stat: Stat, multiplier: f64) -> f64 {
        self.update_cached_equip_stats(unit);
        let character = self.character_mut(unit);
        let old = character
            .item_stat_multipliers
            .get(&(stat as usize))
            .copied()
            .unwrap_or(1.0);
        let new = old * multiplier;
        character.item_stat_multipliers.insert(stat as usize, new);
        // Go fuses newMultiplier - oldMultiplier into old*multiplier - old (character.go 240).
        character.cached_equip_stats[stat] * old.mul_add(multiplier, -old)
    }

    /// Go `ApplyEquipScaling`.
    pub(crate) fn apply_equip_scaling(&mut self, unit: UnitId, stat: Stat, multiplier: f64) {
        let diff = self.apply_equip_scaling_internal(unit, stat, multiplier);
        if self.character(unit).equip_stats_applied {
            self.add_stat(unit, stat, diff);
        }
    }

    /// Go `ApplyDynamicEquipScaling`.
    pub(crate) fn apply_dynamic_equip_scaling(
        &mut self,
        unit: UnitId,
        stat: Stat,
        multiplier: f64,
    ) {
        if self.measuring_stats && !self.is_finalized() {
            self.apply_equip_scaling(unit, stat, multiplier);
        } else {
            let diff = self.apply_equip_scaling_internal(unit, stat, multiplier);
            self.add_stat_dynamic(unit, stat, diff);
        }
    }

    /// Go `applyEquipment`.
    pub(crate) fn apply_equipment(&mut self, unit: UnitId) {
        assert!(
            !self.character(unit).equip_stats_applied,
            "Equipment stats already applied to character!"
        );
        let stats = self.equip_stats(unit);
        self.add_stats(unit, &stats);
        self.character_mut(unit).equip_stats_applied = true;
    }

    /// Go `applyBuildPhaseAuras`.
    pub(crate) fn apply_build_phase_auras(&mut self, unit: UnitId, phase: BuildPhase) {
        self.measuring_stats = true;
        for aura in self.unit(unit).auras.clone() {
            if self.aura(aura).build_phase.matches(phase) {
                self.activate(aura);
            }
        }
        self.measuring_stats = false;
    }

    /// Go `clearBuildPhaseAuras`.
    pub(crate) fn clear_build_phase_auras(&mut self, unit: UnitId, phase: BuildPhase) {
        self.measuring_stats = true;
        for aura in self.unit(unit).auras.clone() {
            if self.aura(aura).build_phase.matches(phase) {
                self.deactivate(aura);
            }
        }
        self.measuring_stats = false;
    }

    /// Go `Character.EnableManaBar`.
    pub(crate) fn enable_mana_bar(&mut self, unit: UnitId) {
        if self.unit(unit).unit_type == UnitType::Pet {
            return self.enable_pet_mana_bar(unit);
        }
        if self.unit(unit).unit_type == UnitType::Player {
            let class = self.character(unit).class.clone();
            let crit_per_int = super::levels::crit_per_intellect(
                crate::data::tables::tables()
                    .crit_per_int_max_level
                    .get(&class)
                    .copied()
                    .unwrap_or(0.0),
            );
            self.unit_mut(unit).sdm.add_stat_dependency(
                Stat::Intellect,
                Stat::SpellCritPercent,
                crit_per_int,
            );
            self.add_stat(unit, Stat::Mana, 20.0 - 15.0 * 20.0);
            self.unit_mut(unit)
                .sdm
                .add_stat_dependency(Stat::Intellect, Stat::Mana, 15.0);
        }
        self.register_spell(
            unit,
            super::spell::SpellConfig {
                action_id: ActionId {
                    other_id: "OtherActionManaGain".to_string(),
                    ..ActionId::default()
                },
                ..Default::default()
            },
        );
        let class = self.character(unit).class.clone();
        // Under Forever's rules every class regenerates a quarter of its Spirit a second up to 50
        // Spirit and 6.25 and an eighth of it above, which meet at 12.5 (docs/mechanics.md). The
        // reference gives Priests and Mages 6.25 and an eighth and every other class 7.5 and a
        // tenth, at any Spirit.
        let forever = self.rules == Rules::Forever;
        let (base, per_spirit) = if class == "ClassPriest" || class == "ClassMage" || forever {
            (6.25, 1.0 / 8.0)
        } else {
            (7.5, 1.0 / 10.0)
        };
        let base_mana = self.character(unit).base_stats[Stat::Mana];
        let character = self.character_mut(unit);
        character.spirit_regen_base = base;
        character.spirit_regen_per_spirit = per_spirit;
        character.spirit_regen_quarter_below_50 = forever;
        let u = self.unit_mut(unit);
        u.mana_bar.enabled = true;
        u.mana_bar.base_mana = base_mana;
        u.current_power_bar = super::sim::PowerBar::Mana;
    }

    /// Go `CritPerAgiMaxLevel[class]`.
    pub(crate) fn crit_per_agi_max_level(&self, unit: UnitId) -> f64 {
        super::levels::crit_per_agility(
            crate::data::tables::tables()
                .crit_per_agi_max_level
                .get(&self.character(unit).class)
                .copied()
                .unwrap_or(0.0),
        )
    }

    /// Go `AddMajorCooldown`.
    pub(crate) fn add_major_cooldown(&mut self, unit: UnitId, mut mcd: MajorCooldown) {
        assert!(
            !self.is_finalized(),
            "Major cooldowns may not be added once finalized!"
        );
        use super::spell::SpellFlag;
        // item_swaps.go RegisterActive: an item's use follows the item.
        let item_id = self.spell(mcd.spell).action_id.item_id;
        if item_id != 0 {
            let slots = super::shared_items::eligible_slots_for_item(self, unit, item_id);
            self.register_item_swap_callback(
                unit,
                &slots,
                super::item_swap::SwapCallback::ItemUse {
                    item_id,
                    slots: slots.clone(),
                },
            );
        }
        let spell = self.spell_mut(mcd.spell);
        spell.flags |= SpellFlag::APL | SpellFlag::MCD;
        let effective = spell.default_cast.effective_time();
        if (mcd.cooldown_type & cooldown_type::SURVIVAL != 0 && effective == 0)
            || mcd.allow_spell_queueing
        {
            spell.flags |= SpellFlag::REACTIVE;
        }
        mcd.timings = Vec::new();
        self.character_mut(unit).initial_major_cooldowns.push(mcd);
    }

    /// Go `majorCooldownManager.finalize`: the configured timings.
    pub(crate) fn finalize_major_cooldowns(&mut self, unit: UnitId) {
        let configs = self.character(unit).cooldown_configs.clone();
        let mcds = self.character(unit).initial_major_cooldowns.clone();
        let mut out = Vec::new();
        for mut mcd in mcds {
            mcd.timings = Vec::new();
            let action = self.spell(mcd.spell).action_id.clone();
            for config in &configs {
                let id = super::agent::proto_to_action_id(config.message("id").expect("filtered"));
                if id == action {
                    mcd.timings = config
                        .f64s("timings")
                        .into_iter()
                        .map(super::sim::seconds)
                        .collect();
                    break;
                }
            }
            out.push(mcd);
        }
        self.character_mut(unit).initial_major_cooldowns = out;
    }

    /// Go `removeInitialMajorCooldown`.
    pub(crate) fn remove_initial_major_cooldown(&mut self, unit: UnitId, action: &ActionId) {
        let mcds = self.character(unit).initial_major_cooldowns.clone();
        let Some(position) = mcds
            .iter()
            .position(|mcd| &self.spell(mcd.spell).action_id == action)
        else {
            return;
        };
        let removed_timer = self.spell(mcds[position].spell).cd.timer;
        let mut mcds = mcds;
        mcds.remove(position);
        if let Some(timer) = removed_timer {
            let mut i = mcds.len();
            while i > 0 {
                i -= 1;
                let spell = self.spell(mcds[i].spell);
                if spell.cd.timer == Some(timer) && spell.action_id.same_action_ignore_tag(action) {
                    mcds.remove(i);
                }
            }
        }
        self.character_mut(unit).initial_major_cooldowns = mcds;
    }

    /// Go `Character.GetOffensiveTrinketCD`.
    pub(crate) fn get_offensive_trinket_cd(&mut self, unit: UnitId) -> TimerId {
        self.category_timer(unit, 1141)
    }

    /// Go `Character.GetConjuredCD`, the timer the mana gems share. The reference gives it
    /// category 30, which no Forever item has: Forever's client (1.60.1.70532, ItemEffect)
    /// puts every mana gem in spell category 1153, with the healthstones, Demonic and Dark Rune
    /// and Thistle Tea, so under Forever rules the gems share the timer of the conjured items
    /// consumes register (docs/mechanics.md).
    pub(crate) fn get_conjured_cd(&mut self, unit: UnitId) -> TimerId {
        match self.rules {
            Rules::Forever => self.category_timer(unit, CONJURED_CATEGORY),
            Rules::GoReference => self.category_timer(unit, 30),
        }
    }

    /// Go `Character.GetPotionCD`.
    pub(crate) fn get_potion_cd(&mut self, unit: UnitId) -> TimerId {
        self.category_timer(unit, 4)
    }

    /// Go `Character.GetMHWeapon` and friends.
    pub(crate) fn mh_weapon(&self, unit: UnitId) -> Option<&items::Item> {
        let item = &self.character(unit).equipment[items::slot::MAIN_HAND];
        (!item.is_empty()).then_some(item)
    }

    pub(crate) fn oh_weapon(&self, unit: UnitId) -> Option<&items::Item> {
        let item = &self.character(unit).equipment[items::slot::OFF_HAND];
        (!item.is_empty()
            && item.weapon_type != "WeaponTypeShield"
            && item.weapon_type != "WeaponTypeOffHand")
            .then_some(item)
    }

    /// Under Forever's rules, whether a Hunter holds a thrown weapon in the ranged slot. The
    /// class can train Thrown (skill line 176, class mask 4 in the live client's
    /// SkillRaceClassInfo), but Auto Shot, the shots, the stings and Volley require a bow, gun or
    /// crossbow (their SpellEquippedItems subclass mask 262156), so none of them can be pressed.
    /// The weapon's own stats still count.
    pub(crate) fn hunter_holds_thrown(&self, unit: UnitId) -> bool {
        self.rules == Rules::Forever
            && self
                .unit(unit)
                .character
                .as_deref()
                .is_some_and(|character| character.class == "ClassHunter")
            && self
                .ranged_weapon(unit)
                .is_some_and(|item| item.ranged_weapon_type == "RangedWeaponTypeThrown")
    }

    pub(crate) fn ranged_weapon(&self, unit: UnitId) -> Option<&items::Item> {
        let item = &self.character(unit).equipment[items::slot::RANGED];
        (!item.is_empty()
            && item.ranged_weapon_type != "RangedWeaponTypeIdol"
            && item.ranged_weapon_type != "RangedWeaponTypeLibram"
            && item.ranged_weapon_type != "RangedWeaponTypeTotem"
            && item.ranged_weapon_type != "RangedWeaponTypeSigil")
            .then_some(item)
    }

    /// Go `HasTrinketEquipped`.
    pub(crate) fn has_trinket_equipped(&self, unit: UnitId, item: i32) -> bool {
        let equipment = &self.character(unit).equipment;
        equipment[items::slot::TRINKET1].id == item || equipment[items::slot::TRINKET2].id == item
    }

    /// Registers a never-expiring aura active from the gear build phase: Go's status auras.
    pub(crate) fn register_permanent_gear_aura(&mut self, unit: UnitId, label: String) -> AuraId {
        let aura = self.get_or_register_aura(
            unit,
            AuraConfig {
                label,
                build_phase: BuildPhase::GEAR,
                duration: super::sim::NEVER_EXPIRES,
                ..Default::default()
            },
        );
        self.make_permanent(aura)
    }

    /// Go `OnSpellRegistered`.
    pub(crate) fn on_spell_registered(
        &mut self,
        unit: UnitId,
        handler: super::spell::SpellRegisteredHandler,
    ) {
        for spell in self.unit(unit).spellbook.clone() {
            handler(self, spell);
        }
        if self.unit(unit).character.is_some() {
            self.character_mut(unit)
                .spell_registration_handlers
                .push(Rc::clone(&handler));
        } else {
            self.unit_mut(unit)
                .spell_registration_handlers
                .push(handler);
        }
    }

    pub(crate) fn spell_registered_handlers(
        &self,
        unit: UnitId,
    ) -> Vec<super::spell::SpellRegisteredHandler> {
        let mut handlers = self.unit(unit).spell_registration_handlers.clone();
        if let Some(character) = self.unit(unit).character.as_deref() {
            handlers.extend(character.spell_registration_handlers.iter().cloned());
        }
        handlers
    }
}

/// The pseudo stats a fresh player has.
pub(crate) fn fresh_pseudo_stats() -> PseudoStats {
    PseudoStats::new()
}

#[cfg(test)]
mod base_stats_tests {
    use super::super::levels::{with_character, Character as Levelling, Sheet};
    use super::*;

    fn attributes(stats: &Stats) -> [f64; 5] {
        [
            stats[Stat::Strength],
            stats[Stat::Agility],
            stats[Stat::Stamina],
            stats[Stat::Intellect],
            stats[Stat::Spirit],
        ]
    }

    fn offset(class: &str, race: &str, rules: Rules) -> [f64; 5] {
        let human = attributes(&base_stats(class, "RaceHuman", rules).unwrap());
        let other = attributes(&base_stats(class, race, rules).unwrap());
        std::array::from_fn(|i| other[i] - human[i])
    }

    /// The level 1 naked character sheets of 6 November 2026: each Skyborne race carries its own
    /// offset from a Human (Strength, Agility, Stamina, Intellect, Spirit). A High Order mage has
    /// 4 more Intellect and 3 less Spirit than a Human one.
    #[test]
    fn skyborne_races_carry_their_own_offsets_under_forever() {
        for class in ["ClassMage", "ClassWarrior", "ClassHunter", "ClassRogue"] {
            if base_stats(class, "RaceHighOrderSkyborne", Rules::Forever).is_some() {
                assert_eq!(
                    offset(class, "RaceHighOrderSkyborne", Rules::Forever),
                    [-3.0, 4.0, -1.0, 4.0, -3.0],
                    "{class}"
                );
            }
            if base_stats(class, "RaceWindshaperSkyborne", Rules::Forever).is_some() {
                assert_eq!(
                    offset(class, "RaceWindshaperSkyborne", Rules::Forever),
                    [-4.0, 3.0, 0.0, -1.0, 3.0],
                    "{class}"
                );
            }
        }
        let human = base_stats("ClassMage", "RaceHuman", Rules::Forever).unwrap();
        let high_order = base_stats("ClassMage", "RaceHighOrderSkyborne", Rules::Forever).unwrap();
        assert_eq!(high_order[Stat::Intellect], human[Stat::Intellect] + 4.0);
        assert_eq!(high_order[Stat::Spirit], human[Stat::Spirit] - 3.0);
    }

    /// The reference keeps its one shared Skyborne offset, and other races are unchanged.
    #[test]
    fn the_reference_and_other_races_keep_the_table() {
        for race in ["RaceHighOrderSkyborne", "RaceWindshaperSkyborne"] {
            assert_eq!(
                offset("ClassWarrior", race, Rules::GoReference),
                [-1.0, 1.0, -1.0, 1.0, 0.0],
                "{race}"
            );
        }
        for race in ["RaceGnome", "RaceTroll", "RaceUndead"] {
            assert_eq!(
                base_stats("ClassMage", race, Rules::Forever),
                base_stats("ClassMage", race, Rules::GoReference),
                "{race}"
            );
        }
    }

    /// A levelling character's attributes are its sheet's own, whatever the race's offset.
    #[test]
    fn a_levelling_sheet_still_replaces_the_attributes() {
        let sheet = Sheet {
            base: [20.0, 21.0, 22.0, 33.0, 34.0],
            ..Sheet::default()
        };
        let character = Levelling {
            level: 20,
            sheet: Some(sheet),
            ..Levelling::default()
        };
        let stats = with_character(character, || {
            base_stats("ClassMage", "RaceHighOrderSkyborne", Rules::Forever).unwrap()
        });
        assert_eq!(attributes(&stats), [20.0, 21.0, 22.0, 33.0, 34.0]);
    }
}
