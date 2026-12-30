#[path = "__basic__/mod.rs"]
mod basic;

#[path = "__bevy_systems__/mod.rs"]
pub mod bevy_systems;

#[path = "__traits__/mod.rs"]
pub mod traits;

mod actor;
mod adapter;
mod apply_error;
mod event_data;
mod events;
mod game_view;
mod mill_instruction;
mod outcome;
mod plugin_change;
mod plugin_rules;
mod question;
mod view_source;

pub use actor::Actor;
pub use adapter::Adapter;
pub use apply_error::ApplyError;
pub use basic::enums::{Action, ArgValue, Destination, ObjectOrPlayer, Phase, ZoneKind};
pub use basic::newtypes::{CardId, PlayerId};
pub use basic::structs::{Answer, EventEntry, NamedArg, PermanentInfo, Waiting, ZoneCards};
pub use basic::type_aliases::{EventRule, Plugin, StateBasedRule};
pub use event_data::EventData;
pub use events::Events;
pub use game_view::GameView;
pub use mill_instruction::MillInstruction;
pub use outcome::Outcome;
pub use plugin_change::PluginChange;
pub use plugin_rules::PluginRules;
pub use question::Question;
pub use view_source::ViewSource;
