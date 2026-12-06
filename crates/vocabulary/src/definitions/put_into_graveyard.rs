use crate::prelude::*;

/// 404.1. A player’s graveyard is their discard pile.
///
/// Any object that’s countered, discarded, destroyed, or sacrificed is put on top of its owner’s
/// graveyard, as is any instant or sorcery spell that’s finished resolving. Each player’s graveyard
/// starts out empty.
pub const PUT_INTO_GRAVEYARD: logic::Definition<events::PutIntoZone> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("404.1/put-into-graveyard");

fn default() -> logic::Definition {
    (PUT_INTO_ZONE & zone_is(GRAVEYARD).of(events::PutIntoZone::TO)).into()
}
