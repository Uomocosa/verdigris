#[path = "__basic__/mod.rs"]
mod basic;

#[path = "__bevy_systems__/mod.rs"]
pub mod bevy_systems;

#[path = "__traits__/mod.rs"]
pub mod traits;

mod actor;
mod depth_guard;
mod depth_limited_deserializer;
pub mod events;
mod game_snapshot;
mod known_cards;
mod plugin_change;
mod plugin_rules;
mod rule_placement;
mod snapshot_reads;
mod wasm_cards;
mod wasm_guest;
mod wasm_guests;
mod wasm_reads;
mod wasm_rule;

pub use actor::Actor;
pub(crate) use basic::enums::{RuleCarry, RuleSchedule};
pub(crate) use basic::structs::HostData;
pub use basic::structs::Seen;
pub(crate) use basic::type_aliases::CarriedOutcome;
pub use basic::type_aliases::Plugin;
pub(crate) use basic::type_aliases::{
    BattlefieldPermanents, DidWriter, GameRuleState, LifeGains, LifeLosses, ResolveReader,
    TappedQuery,
};
pub use depth_guard::DepthGuard;
pub use depth_limited_deserializer::{DepthLimitedDeserializer, MAX_DEPTH};
pub use events::Events;
pub use game_snapshot::GameSnapshot;
pub use known_cards::KnownCards;
pub use plugin_change::PluginChange;
pub use plugin_rules::PluginRules;
pub(crate) use rule_placement::RulePlacement;
pub use snapshot_reads::SnapshotReads;
pub use verdigris_plugin::{ApplyError, PendingQuestion, Waiting};
pub(crate) use wasm_cards::{MAX_CARD_ELEMENTS, MAX_CARD_HINT};
pub use wasm_cards::{MAX_PLUGIN_CARD_BYTES, MAX_PLUGIN_CARDS, WasmCards};
pub use wasm_guest::WasmGuest;
pub use wasm_guests::WasmGuests;
pub use wasm_reads::WasmReads;
pub use wasm_rule::WasmRule;
