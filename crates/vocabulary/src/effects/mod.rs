#[path = "__basic__/mod.rs"]
mod basic;

pub use basic::card_text::{
    additional_phase, become_color, counter, destroy, discard, draw, exile, gain, gain_life, get,
    lose_life, mill, target, win_the_game,
};
pub use basic::enums::{Duration, EffectKind, Layered, Modification};
pub use basic::filter_builders::{
    another_creature, any_target, creature, creature_spell, enchantment, instant_spell,
    nonblack_creature, noncreature_spell, spell,
};

#[path = "__traits__/mod.rs"]
pub mod traits;

mod deals_damage;
pub use deals_damage::DealsDamage;

mod effect;
pub use effect::Effect;

mod filter;
pub use filter::Filter;

mod target;
pub use target::Target;

mod token_definition;
pub use token_definition::TokenDefinition;

mod zone_ref;
pub use zone_ref::ZoneRef;
