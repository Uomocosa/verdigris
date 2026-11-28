#[path = "__basic__/mod.rs"]
mod basic;
mod game_history;

pub use basic::structs::HappenedRow;
pub use basic::structs::WasRow;
pub use game_history::GameHistory;
