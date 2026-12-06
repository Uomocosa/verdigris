use crate::prelude::*;

/// 400.6. If an object would move from one zone to another, determine what event is moving the
/// object. ... Then the event moves the object.
pub const PUT_INTO_ZONE: logic::Definition<events::PutIntoZone> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("400.6/put-into-zone");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::PutIntoZone>()
}
