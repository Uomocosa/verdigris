use crate::prelude::*;

/// 700.4. The term dies means “is put into a graveyard from the battlefield.”
pub const DIE: logic::Definition<events::MoveToZone> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("700.4/die");

fn default() -> logic::Definition {
    (put_into(GRAVEYARD) & leave(BATTLEFIELD)).into()
}
