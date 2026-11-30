pub use vocabulary::abilities::{
    Ability, ActivatedAbility, ActivationCost, Continuous, DealsDamage, Replacement, StaticAbility,
    Trigger, TriggerEvent, TriggeredAbility, at, begin_the_game_with_it_on_the_battlefield,
    opening_hand_action, tap_add, when, whenever,
};

#[path = "__traits__/mod.rs"]
pub mod traits;
