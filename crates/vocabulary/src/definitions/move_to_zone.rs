use crate::prelude::*;

/// 400.6. If an object would move from one zone to another, determine what event is moving the
/// object. ... Then the event moves the object.
pub const MOVE_TO_ZONE: logic::Definition<events::MoveToZone> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("400.6/move-to-zone");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::MoveToZone>()
}
