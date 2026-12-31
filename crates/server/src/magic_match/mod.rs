#[path = "__basic__/mod.rs"]
mod basic;
pub mod constants;
mod magic_match;
mod match_error;

pub use basic::{ChoiceOffer, ManaOffer, OfferedMove, PreparedMove};
pub use magic_match::MagicMatch;
pub use match_error::MatchError;
