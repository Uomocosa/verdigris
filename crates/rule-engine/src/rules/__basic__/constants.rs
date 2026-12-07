/// Guards the settle loop: 614.5 gives each replacement effect one opportunity to affect an event
/// or a modified event that replaces it, so an endless announcement chain is a bug, not a game.
pub const MAX_SETTLE_PASSES: u32 = 64;
