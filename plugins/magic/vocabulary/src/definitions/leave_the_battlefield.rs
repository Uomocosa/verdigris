use crate::prelude::*;

/// 603.6c Leaves-the-battlefield abilities trigger when a permanent moves from the battlefield
/// to another zone, or when a phased-in permanent leaves the game because its owner leaves the
/// game.
#[definition("603.6c/leave-the-battlefield")]
pub fn leave_the_battlefield() -> Definition<events::MoveToZone> {
    leave(BATTLEFIELD)
}
