#[path = "__basic__/mod.rs"]
mod basic;
pub mod constants;
mod magic_match;
mod match_error;

pub use basic::ManaOffer;
pub use basic::OfferedMove;
pub use magic_match::MagicMatch;
pub use match_error::MatchError;
