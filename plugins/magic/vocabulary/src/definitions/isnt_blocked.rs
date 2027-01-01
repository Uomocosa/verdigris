use crate::prelude::*;

/// 509.3g
///
/// An ability that reads “Whenever [a creature] attacks and isn’t blocked, . . .” triggers if no
/// creatures are declared as blockers for that creature. It will trigger even if the creature was
/// never declared as an attacker (for example, if it entered the battlefield attacking). It won’t
/// trigger if the attacking creature is blocked and then all its blockers are removed from combat.
///
/// Written with its state as `ATTACKING & ISNT_BLOCKED`: the event is 509.1h, the creature
/// becoming an unblocked creature, and “attacking” is checked on that creature.
#[definition("509.3g/isnt-blocked")]
pub fn isnt_blocked() -> Definition<events::BecomeUnblocked> {
    events::BecomeUnblocked::happens()
}
