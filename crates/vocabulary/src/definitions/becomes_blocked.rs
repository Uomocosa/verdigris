use crate::prelude::*;

/// 509.3c
///
/// An ability that reads “Whenever [a creature] becomes blocked, . . .” generally triggers only
/// once each combat for that creature, even if it’s blocked by multiple creatures. It will trigger
/// if that creature becomes blocked by at least one creature declared as a blocker. It will also
/// trigger if that creature becomes blocked by an effect or by a creature that’s put onto the
/// battlefield as a blocker, but only if the attacking creature was an unblocked creature at that
/// time. (See rule 509.1h.)
pub const BECOMES_BLOCKED: logic::Definition<events::BecomeBlocked> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("509.3c/becomes-blocked");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::BecomeBlocked>()
}
