#![recursion_limit = "256"]
#![cfg_attr(test, allow(clippy::panic_in_result_fn))]
pub use magic_vocabulary::{cost, mana_symbol};
pub mod abilities;
pub mod actions;
mod attempt;
#[path = "__basic__/mod.rs"]
mod basic;
pub mod cards;
#[path = "../__comprehensive_rules__/mod.rs"]
mod comprehensive_rules;
pub mod counters;
pub mod damage;
pub mod declarations;
pub mod effects;
#[path = "../__restrictions__/mod.rs"]
mod restrictions;
pub use magic_vocabulary::events;
mod game_mut_to_be_deleted;
mod game_to_be_deleted;
pub mod history;
pub mod hooks;
pub mod keywords;
pub mod players;
pub mod prelude;
pub mod rule_interpreters;
pub mod rules;
pub(crate) use rule_interpreters::{datalog, rust};
pub mod plugins;
mod rules_plugin;
pub mod stack;
pub mod statics;
#[cfg(feature = "testing")]
pub mod testing;
pub mod turns;
pub mod zones;

pub use attempt::Attempt;
pub use basic::components::AnswerStore;
pub use basic::constants::LEGEND;
pub use basic::enums::RuleSet;
pub use basic::messages::{Did, HooksDone, May, Resolve};
pub use basic::newtypes::Rule;
pub use basic::resources::EventsAnnounced;
pub use basic::resources::GameEnded;
pub use basic::resources::StateBasedActionsPerformed;
pub use basic::schedules::SettleEvents;
pub use basic::schedules::StateBasedActions;
pub use basic::schedules::TriggerStack;
pub use basic::structs::StoredAnswer;
pub use game_mut_to_be_deleted::GameMutToBeDeleted;
pub use game_to_be_deleted::GameToBeDeleted;
pub use rules_plugin::RulesPlugin;

mod constants;
pub use constants::{
    CHOOSE_ASSIST, CHOOSE_DEFENDING_PLAYER, CHOOSE_PAYMENT_CARDS, CHOOSE_TARGETS, COMMANDER_RETURN,
    GRAVEYARD_ORDER, MAX_STATE_BASED_PASSES, MAY, ORDER_TRIGGERS, REVEAL_CONSPIRACY, SPLICE,
};
pub use effects::{
    another, any_target, attacking, controlled_by, creature, enchantment, spell, token,
};
pub use magic_vocabulary::PLAYER;
pub use magic_vocabulary::{
    ATTACK, ATTACK_ALONE, ATTRACTION, BATTLEFIELD, BEGINNING_OF_COMBAT, CITYS_BLESSING, CLEANUP,
    COMBAT_DAMAGE, COMMAND_ZONE, COMMANDER_RETURN_ASKED, DAMAGE_MARKED, DECLARE_ATTACKERS,
    DECLARE_BLOCKERS, END_STEP, EQUIPMENT, EXILE, EXILED, FACE_DOWN, FACE_DOWN_CONSPIRACY,
    FIRST_CARD_DRAWN_THIS_TURN, FIRST_STRIKE_DAMAGE_STEP, GRAVEYARD, HAND, HARNESSED, LIBRARY,
    LORE, LOSES_LIFE, MAIN_1, MAIN_2, MINUS_ONE_MINUS_ONE, MONSTROUS, OPPONENT, PLUS_ONE_PLUS_ONE,
    REGULAR_DAMAGE_STEP, RENOWNED, RESOLUTION_CAUSE, REVEALED_COMPANION, SADDLED, SAGA, SOLVED,
    STACK, THIS, UNTAP, UPKEEP, YOU,
};

#[path = "../mtds/mod.rs"]
mod mtds;
