use crate::prelude::*;

/// 509.3g
///
/// An ability that reads “Whenever [a creature] attacks and isn’t blocked, . . .” triggers if no
/// creatures are declared as blockers for that creature. It will trigger even if the creature was
/// never declared as an attacker (for example, if it entered the battlefield attacking). It won’t
/// trigger if the attacking creature is blocked and then all its blockers are removed from combat.
pub const ATTACKS_AND_ISNT_BLOCKED: logic::Definition<events::BecomeUnblocked> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("509.3g/attacks-and-isnt-blocked");

const fn default() -> logic::Definition {
    logic::Definition::event::<events::BecomeUnblocked>()
}
