use crate::prelude::*;

/// Moving an object from one zone to another, as the event that moves it.
///
/// 400.6. If an object would move from one zone to another, determine what event is moving the
/// object. If the object is moving to a public zone and its owner will be able to look at it in
/// that zone, its owner looks at it to see if it has any abilities that would affect the move. If
/// the object is moving to the battlefield, each other player who will be able to look at it in
/// that zone does so. Then any appropriate replacement effects, whether they come from that object
/// or from elsewhere, are applied to that event. If any effects or rules try to do two or more
/// contradictory or mutually exclusive things to a particular object, that object’s controller—or
/// its owner if it has no controller—chooses which effect to apply, and what that effect does.
/// (Note that multiple instances of the same thing may be mutually exclusive; for example, two
/// simultaneous “destroy” effects.) Then the event moves the object.
pub const MOVE_TO_ZONE: logic::Definition<events::MoveToZone> = logic::Definition::new(ID, default);

/// The object a move changes the zone of (400.6: “If an object would move from one zone to
/// another”).
#[must_use]
pub const fn moved_object() -> terms::ArgId {
    events::MoveToZone::OBJECT
}

/// The zone a move moves the object from (400.6).
#[must_use]
pub const fn moved_from() -> terms::ArgId {
    events::MoveToZone::FROM
}

/// The zone a move moves the object to (400.6).
#[must_use]
pub const fn moved_to() -> terms::ArgId {
    events::MoveToZone::TO
}

const ID: terms::DefinitionId = terms::DefinitionId("400.6/move-to-zone");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::MoveToZone>()
}
