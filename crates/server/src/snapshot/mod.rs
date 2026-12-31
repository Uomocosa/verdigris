#[path = "__basic__/mod.rs"]
mod basic;
mod card_snapshot;

pub use basic::CardVisibility;
pub use basic::structs::{BoardSnapshot, CounterSnapshot, PlayerSnapshot};
pub use card_snapshot::CardSnapshot;
