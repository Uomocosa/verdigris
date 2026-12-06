use crate::prelude::*;

/// 603.6c Leaves-the-battlefield abilities trigger when a permanent moves from the battlefield
/// to another zone, or when a phased-in permanent leaves the game because its owner leaves the
/// game.
pub const LEAVE_THE_BATTLEFIELD: logic::Definition<events::PutIntoZone> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("603.6c/leaves-the-battlefield");

fn default() -> logic::Definition {
    (PUT_INTO_ZONE & zone_is(terms::ZoneName::Battlefield).of(events::PutIntoZone::FROM)).into()
}
