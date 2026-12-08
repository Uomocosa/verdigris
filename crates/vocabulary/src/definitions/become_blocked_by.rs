use crate::prelude::*;

/// 509.3d
///
/// An ability that reads “Whenever [a creature] becomes blocked by a creature, . . .” triggers once
/// for each creature that blocks the specified creature. It triggers if a creature is declared as a
/// blocker for the attacking creature. It will also trigger if an effect causes a creature to block
/// the attacking creature, but only if it wasn’t already blocking that attacking creature at that
/// time. In addition, it will trigger if a creature is put onto the battlefield blocking that
/// creature. It won’t trigger if the creature becomes blocked by an effect rather than a creature.
///
/// # Notes
///
/// Only declared blockers are performed today: the 509.3d words “In addition, it will trigger if a
/// creature is put onto the battlefield blocking that creature” are not implemented — no code path
/// puts a creature onto the battlefield blocking. “It will also trigger if an effect causes a
/// creature to block the attacking creature” is covered only when the effect performs
/// `DeclareBlocker`.
pub const BECOME_BLOCKED_BY: logic::Definition<events::DeclareBlocker> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("509.3d/becomes-blocked-by-a-creature");

const fn default() -> logic::Definition {
    logic::Definition::event_by::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER)
}
