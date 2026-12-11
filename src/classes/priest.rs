//! Priest class mechanics. Shared Priest spells live in spells, talents with dynamic behavior
//! in talents.

pub(crate) mod agent;
pub(crate) mod prepare;
pub(crate) mod prepared;
pub(crate) mod spells;
pub(crate) mod talents;

/// Flash Heal ranks followed by Holy Binding.
const FLASH_HEAL: &[i32] = &[2061, 9472, 9473, 9474, 10915, 10916, 10917];
/// The priest's triggered self heal, observed in Forever raid events.
const HOLY_BINDING_HEAL: i32 = 1_328_570;
