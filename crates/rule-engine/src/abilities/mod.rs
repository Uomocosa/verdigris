pub use vocabulary::card_text::{
    at, begin_the_game_with_it_on_the_battlefield, opening_hand_action, tap_add, when, whenever,
};
pub use vocabulary::logic::Ability;
pub use vocabulary::logic::Cost;
pub use vocabulary::terms::{
    ActivatedAbility, Continuous, Modification, PermanentActivation, Replacement, SelfCost,
    StaticAbility, Timing, Trigger, TriggerEvent, TriggeredAbility,
};

mod pair_numbering;

pub use pair_numbering::PairNumbering;

#[path = "__traits__/mod.rs"]
pub mod traits;
