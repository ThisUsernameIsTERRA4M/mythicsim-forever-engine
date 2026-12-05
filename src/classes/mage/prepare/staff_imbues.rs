//! Forever's Mage staff imbues, from the client 1.60.1.71309 rows (wago.tools `wowf`): Scroll of
//! Imbue Accuracy (item 277494, level 25) and Scroll of Imbue Precision (item 277502, level 46),
//! both Mage only (ItemSparse AllowableClass 128) and found in the Mage's Bundle of Scrolls. Neither
//! row is in the pinned game data, so the values below are client literals.
//!
//! Each scroll's use spell (1302306 and 1302310) is a 3 second cast whose one effect is type 360,
//! the class imbue effect of a Rogue's poisons, a Shaman's weapon imbues and a Warlock's Firestone
//! and Spellstone, on a staff alone (SpellEquippedItems: weapon class 2, subclass mask 1024). So it
//! takes the class imbue slot, beside the permanent enchant and beside a stone or oil in the
//! temporary enchant slot (effect 54, `consumables.mhImbueId`), and one scroll replaces the other.
//! The enchantments last an hour and each carries one stat effect (type 5):
//! - Accuracy, enchantment 8711: 5 hit rating (stat 31), the tooltip's "increasing your chance to
//!   hit with spells by 0.5%";
//! - Precision, enchantment 8718: 14 crit rating (stat 32), the tooltip's "increasing your chance to
//!   critically hit by 1.0%".
//!
//! Forever counts gear hit and crit for melee and spells alike (`unify_gear_hit_and_crit`), so each
//! rating goes to both kinds.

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

/// One scroll: its use spell, its enchantment's name and the stats the enchantment gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StaffImbue {
    pub item: i32,
    spell: i32,
    name: &'static str,
    hit_rating: f64,
    crit_rating: f64,
}

const STAFF_IMBUES: [StaffImbue; 2] = [
    StaffImbue {
        item: SCROLL_OF_IMBUE_ACCURACY,
        spell: 1302306,
        name: "Imbue Accuracy",
        hit_rating: 5.0,
        crit_rating: 0.0,
    },
    StaffImbue {
        item: SCROLL_OF_IMBUE_PRECISION,
        spell: 1302310,
        name: "Imbue Precision",
        hit_rating: 0.0,
        crit_rating: 14.0,
    },
];

impl StaffImbue {
    fn stats(&self) -> Stats {
        Stats::from_pairs(&[
            (Stat::MeleeHitRating, self.hit_rating),
            (Stat::SpellHitRating, self.hit_rating),
            (Stat::MeleeCritRating, self.crit_rating),
            (Stat::SpellCritRating, self.crit_rating),
        ])
    }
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
                    "staff imbue {id}: a Mage's staff imbue is Scroll of Imbue Accuracy \
                     ({SCROLL_OF_IMBUE_ACCURACY}) or Scroll of Imbue Precision \
                     ({SCROLL_OF_IMBUE_PRECISION})"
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
