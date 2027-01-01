mod action;
mod ask_queue;
#[path = "__basic__/mod.rs"]
mod basic;
mod choice;
mod count;
mod pending_choice;
mod pick_choice;

pub use action::Action;
pub use ask_queue::AskQueue;
pub use basic::enums::{CandidateCheck, Candidates, ChoiceWhy};
pub use basic::look_check::LookCheck;
pub use basic::messages::{Answered, Ask, DiscardRequest, PlayerAction, Rejected};
pub use basic::resources::{AcceptedMays, LegalActions, PendingMayAsks};
pub use basic::search_check::SearchCheck;
pub use basic::structs::{
    BlockAssignment, DamageAssignment, DeclarationWhy, ReplacementChoice, RequiredCombatDamage,
};
pub use choice::Choice;
pub use count::Count;
pub use magic_vocabulary::terms::{CastForm, ChoiceId};
pub use pending_choice::PendingChoice;
pub use pick_choice::PickChoice;

#[path = "__bevy_systems__/mod.rs"]
pub mod bevy_systems;

mod combat_damage_choice;
pub use combat_damage_choice::CombatDamageChoice;

mod mode_choice;
pub use mode_choice::ModeChoice;

mod number_choice;
pub use number_choice::NumberChoice;
