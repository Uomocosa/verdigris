use crate::prelude::*;

/// 700.4. The term dies means “is put into a graveyard from the battlefield.”
pub const DIES: logic::Definition<events::LeaveTheBattlefield> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("700.4/dies");

fn default() -> logic::Definition {
    logic::Definition::event::<events::LeaveTheBattlefield>()
        & in_zone(
            GRAVEYARD.into(),
            events::LeaveTheBattlefield::NEW_OBJECT.owner(),
        )
        .of(events::LeaveTheBattlefield::NEW_OBJECT)
}
