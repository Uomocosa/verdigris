use crate::prelude::*;

/// 404.1. A player’s graveyard is their discard pile.
///
/// Any object that’s countered, discarded, destroyed, or sacrificed is put on top of its owner’s
/// graveyard, as is any instant or sorcery spell that’s finished resolving. Each player’s graveyard
/// starts out empty.
#[definition("404.1/put-into-graveyard")]
pub fn put_into_graveyard() -> Definition<events::MoveToZone> {
    put_into(GRAVEYARD)
}
