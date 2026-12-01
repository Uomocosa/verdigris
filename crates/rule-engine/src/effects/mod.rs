#[path = "__basic__/mod.rs"]
mod basic;

pub use basic::card_text::creates;
pub use basic::components::{ContinuousEffect, RegenerationShield, SourceTimestamp};
pub use basic::messages::{ColorChanged, KeywordGranted, LifeTotalSet, PowerToughnessModified};
pub use vocabulary::card_text::{
    additional_phase, another_creature, any_target, attacking, become_color,
    blocking_or_blocked_by, card, controlled_by, counter, creature, creature_spell, destroy,
    destroy_all, discard, double_power, draw, enchantment, enchantment_spell, exile, gain,
    gain_life, get, instant_spell, lose_life, mill, nonblack_creature, noncreature_spell, owned_by,
    player, regenerate, sacrifice, set_life_total, spell, takes_an_extra_turn, target, token,
    win_the_game,
};
pub use vocabulary::logic::{Effect, Filter, Target};
pub use vocabulary::terms::effect_deals_damage::DealsDamage;
pub use vocabulary::terms::{Duration, EffectKind, Layered, Modification, ZoneRef};

mod timestamp;
pub use timestamp::Timestamp;

mod token_definition;
pub use token_definition::TokenDefinition;
