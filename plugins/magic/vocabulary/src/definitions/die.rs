use crate::prelude::*;

/// 700.4. The term dies means “is put into a graveyard from the battlefield.”
#[definition("700.4/die")]
pub fn die() -> Definition<events::MoveToZone> {
    put_into(GRAVEYARD) & leave(BATTLEFIELD)
}
