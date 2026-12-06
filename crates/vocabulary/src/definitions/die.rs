use crate::prelude::*;

/// 700.4. The term dies means “is put into a graveyard from the battlefield.”
pub const DIE: logic::Definition<events::PutIntoZone> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("700.4/dies");

fn default() -> logic::Definition {
    (PUT_INTO_GRAVEYARD & zone_is(BATTLEFIELD).of(events::PutIntoZone::FROM)).into()
}
