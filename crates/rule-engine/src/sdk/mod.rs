#[path = "__basic__/mod.rs"]
mod basic;

#[path = "__bevy_systems__/mod.rs"]
pub mod bevy_systems;

#[path = "__traits__/mod.rs"]
pub mod traits;

mod actor;
mod adapter;
mod events;
mod game_view;
mod mill_instruction;
mod outcome;
mod question;
mod view_source;

pub use actor::Actor;
pub use adapter::Adapter;
pub use basic::enums::{Action, EventData, Phase, ZoneKind};
pub use basic::newtypes::{CardId, PlayerId};
pub use basic::structs::{Answer, EventEntry, PermanentInfo, Waiting, ZoneCards};
pub use basic::type_aliases::{EventRule, StateBasedRule};
pub use events::Events;
pub use game_view::GameView;
pub use mill_instruction::MillInstruction;
pub use outcome::Outcome;
pub use question::Question;
pub use view_source::ViewSource;
