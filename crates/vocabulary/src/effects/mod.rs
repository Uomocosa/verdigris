#[path = "__basic__/mod.rs"]
mod basic;

pub use basic::card_text::{
    additional_phase, become_color, counter, creates, destroy, destroy_all, discard, double_power,
    draw, exile, gain, gain_life, get, lose_life, mill, regenerate, sacrifice, set_life_total,
    takes_an_extra_turn, target, win_the_game,
};
pub use basic::enums::{Duration, EffectKind, Layered, Modification};
pub use basic::filter_builders::{
    another_creature, any_target, attacking, blocking_or_blocked_by, card, controlled_by, creature,
    creature_spell, enchantment, enchantment_spell, instant_spell, nonblack_creature,
    noncreature_spell, owned_by, player, spell, token,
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
