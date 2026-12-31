#[path = "__basic__/mod.rs"]
mod basic;
mod card_snapshot;

pub use basic::structs::{BoardSnapshot, CounterSnapshot, PlayerSnapshot, StackSnapshot};
pub use basic::{CardVisibility, StackTarget};
pub use card_snapshot::CardSnapshot;
