#[path = "__basic__/mod.rs"]
mod basic;

pub use basic::card_text::create;
pub use basic::components::{ContinuousEffect, SourceTimestamp};
pub use magic_vocabulary::card_text::{
    additional_phase, another, any_target, artifact, as_, attacking, become_color, black,
    blocking_or_blocked_by, card, controlled_by, counter, creature, destroy, discard, double_power,
    draw, enchantment, exile, face_down, gain, gain_control_of, gain_life, get, in_zone, land,
    lose_life, mill, owned_by, pay, permanent, phase_in, phase_out, phased_out, regenerate,
    regeneration_applied, reveal, sacrifice, set_life_total, spell, take_an_extra_turn, tap,
    tapped, target, token, turn_face_down, up_to, win_the_game,
};
pub use magic_vocabulary::logic::{Effect, Filter, Target};
pub use magic_vocabulary::terms::effect_deals_damage::DealsDamage;
pub use magic_vocabulary::terms::{
    AnyTime, Banding, Duration, EffectKind, Layered, Modification, SectorChoice, StateBased,
    TurnBased, Zone,
};

mod layer_changed;
mod regeneration_shield;
pub use layer_changed::LayerChanged;
pub use regeneration_shield::RegenerationShield;

mod timestamp;
pub use timestamp::Timestamp;

mod token_definition;
pub use token_definition::TokenDefinition;
