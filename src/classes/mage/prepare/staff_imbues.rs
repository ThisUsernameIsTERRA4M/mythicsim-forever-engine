//! Forever's Mage staff imbues, from the client 1.60.1.71542 rows (wago.tools `wowf`; the hit and
//! crit scrolls were first read from 1.60.1.71309). The scrolls are Mage only (ItemSparse
//! AllowableClass 128), found in the Mage's Bundle of Scrolls. None of the rows is in the pinned
//! game data, so the values below are client literals.
//!
//! Each scroll's use spell is a 3 second cast whose one effect is type 360, the class imbue effect
//! of a Rogue's poisons, a Shaman's weapon imbues and a Warlock's Firestone and Spellstone, on a
//! staff alone (SpellEquippedItems: weapon class 2, subclass mask 1024). So it takes the class
//! imbue slot, beside the permanent enchant and beside a stone or oil in the temporary enchant slot
//! (effect 54, `consumables.mhImbueId`), and one scroll replaces another: a Mage has one of them.
//! The enchantments last an hour and each carries one effect:
//! - Accuracy (item 277494, level 25), enchantment 8711: 5 hit rating (effect 5, stat 31), the
//!   tooltip's "increasing your chance to hit with spells by 0.5%";
//! - Precision (item 277502, level 46), enchantment 8718: 14 crit rating (stat 32), the tooltip's
//!   "increasing your chance to critically hit by 1.0%";
//! - Greater Flame (item 277500, level 46), enchantment 8716: the equip spell 1306581 (effect 3),
//!   Mod Damage Done (aura 13) of 20 on the Fire school (mask 4), the tooltip's "increasing damage
//!   done with Fire spells and effects by up to 20";
//! - Greater Frost (item 277501, level 46), enchantment 8717: spell 1306582, 20 on Frost (mask 16);
//! - Flame (item 277497, level 25), enchantment 8713: spell 1306579, 12 on Fire;
//! - Frost (item 277485, level 16), enchantment 8709: spell 1306518, 8 on Frost;
//! - Lesser Flame (item 274947, level 5), enchantment 8700: 4 of stat 85, Fire spell damage
//!   ("increasing damage done by Fire spells and effects by up to 4").
//!
//! The client has no staff scroll for the Arcane, Shadow, Nature or Holy school. Its other Mage
//! scrolls are not here: Striking, Quickening and Spark carry procs, Baleflame and Balefrost carry
//! stats the sim has no row for, Chillknife, Iceknife and Manablade go on a dagger, and Spellbreak
//! (277503) still points at Lesser Flame's use spell.
//!
//! Forever counts gear hit and crit for melee and spells alike (`unify_gear_hit_and_crit`), so each
//! rating goes to both kinds. A school's spell damage is the stat a Fire Power enchant or an Elixir
//! of Frost Power gives.

use crate::contracts::prepared_v2::ActionId;
use crate::contracts::request::Message;
use crate::prepare::items::slot;
use crate::prepare::sim::{AuraConfig, BuildPhase, Sim, UnitId, NEVER_EXPIRES};
use crate::prepare::stats::{Stat, Stats};
use crate::prepare::Refusal;

/// Scroll of Imbue Accuracy.
pub(crate) const SCROLL_OF_IMBUE_ACCURACY: i32 = 277494;
/// Scroll of Imbue Precision.
pub(crate) const SCROLL_OF_IMBUE_PRECISION: i32 = 277502;
/// Scroll of Imbue Greater Flame.
pub(crate) const SCROLL_OF_IMBUE_GREATER_FLAME: i32 = 277500;
/// Scroll of Imbue Greater Frost.
pub(crate) const SCROLL_OF_IMBUE_GREATER_FROST: i32 = 277501;
/// Scroll of Imbue Flame.
pub(crate) const SCROLL_OF_IMBUE_FLAME: i32 = 277497;
/// Scroll of Imbue Frost.
pub(crate) const SCROLL_OF_IMBUE_FROST: i32 = 277485;
/// Scroll of Imbue Lesser Flame.
pub(crate) const SCROLL_OF_IMBUE_LESSER_FLAME: i32 = 274947;

/// One scroll: its use spell, the use spell's name and the stats its enchantment gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StaffImbue {
    pub item: i32,
    spell: i32,
    name: &'static str,
    stats: &'static [(Stat, f64)],
}

const STAFF_IMBUES: [StaffImbue; 7] = [
    StaffImbue {
        item: SCROLL_OF_IMBUE_ACCURACY,
        spell: 1302306,
        name: "Imbue Accuracy",
        stats: &[(Stat::MeleeHitRating, 5.0), (Stat::SpellHitRating, 5.0)],
    },
    StaffImbue {
        item: SCROLL_OF_IMBUE_PRECISION,
        spell: 1302310,
        name: "Imbue Precision",
        stats: &[(Stat::MeleeCritRating, 14.0), (Stat::SpellCritRating, 14.0)],
    },
    StaffImbue {
        item: SCROLL_OF_IMBUE_GREATER_FLAME,
        spell: 1302311,
        name: "Imbue Greater Flame",
        stats: &[(Stat::FireDamage, 20.0)],
    },
    StaffImbue {
        item: SCROLL_OF_IMBUE_GREATER_FROST,
        spell: 1302312,
        name: "Imbue Greater Frost",
        stats: &[(Stat::FrostDamage, 20.0)],
    },
    StaffImbue {
        item: SCROLL_OF_IMBUE_FLAME,
        spell: 1302304,
        name: "Imbue Flame",
        stats: &[(Stat::FireDamage, 12.0)],
    },
    StaffImbue {
        item: SCROLL_OF_IMBUE_FROST,
        spell: 1302283,
        name: "Imbue Frost",
        stats: &[(Stat::FrostDamage, 8.0)],
    },
    StaffImbue {
        item: SCROLL_OF_IMBUE_LESSER_FLAME,
        spell: 1295720,
        name: "Imbue Lesser Flame",
        stats: &[(Stat::FireDamage, 4.0)],
    },
];

impl StaffImbue {
    fn stats(&self) -> Stats {
        Stats::from_pairs(self.stats)
    }
}

/// The scrolls a request may name, as the refusal lists them: "Imbue Accuracy (277494), ...".
fn scroll_list() -> String {
    STAFF_IMBUES
        .iter()
        .map(|imbue| format!("{} ({})", imbue.name, imbue.item))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The scroll `MageOptions.staff_imbue_id` names (a Rust-only field, `FOREVER_FIELDS`): none for 0,
/// a refusal for any other item.
pub(super) fn staff_imbue_option(class_options: &Message) -> Result<Option<StaffImbue>, Refusal> {
    let id = class_options.i32("staff_imbue_id");
    if id == 0 {
        return Ok(None);
    }
    STAFF_IMBUES
        .iter()
        .find(|imbue| imbue.item == id)
        .copied()
        .map(Some)
        .ok_or_else(|| {
            Refusal::new(
                "class_option",
                format!(
                    "staff imbue {id}: a Mage's staff imbue is one of the Scrolls of {}",
                    scroll_list()
                ),
            )
        })
}

/// The imbue on the staff in the main hand, all fight. A main hand that is not a staff cannot take
/// it, so it adds nothing there. An item swap that changes the main hand is not ported.
pub(super) fn register_staff_imbue(sim: &mut Sim, unit: UnitId, imbue: StaffImbue) {
    if sim.character(unit).equipment[slot::MAIN_HAND].weapon_type != "WeaponTypeStaff" {
        return;
    }
    let swaps_main_hand = sim
        .item_swap(unit)
        .is_some_and(|swap| swap.un_equipped[slot::MAIN_HAND].id != 0);
    if swaps_main_hand {
        sim.item_swap_unported(unit, format!("the staff imbue {}", imbue.name));
    }
    let aura = sim.register_aura(
        unit,
        AuraConfig {
            label: imbue.name.to_string(),
            action_id: Some(ActionId {
                spell_id: imbue.spell,
                ..ActionId::default()
            }),
            build_phase: BuildPhase::GEAR,
            duration: NEVER_EXPIRES,
            ..AuraConfig::default()
        },
    );
    let aura = sim.make_permanent(aura);
    sim.attach_stats_buff(aura, imbue.stats());
}
