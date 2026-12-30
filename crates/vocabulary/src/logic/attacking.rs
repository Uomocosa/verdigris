use crate::card_text;
use crate::events;
use crate::logic;

/// The state “attacking creature”, as a constant so that it reads with `&` like a definition:
/// `THIS.provided(ATTACKING & ISNT_BLOCKED)`.
///
/// 508.1k Each chosen creature still controlled by the active player becomes an attacking creature.
/// It remains an attacking creature until it’s removed from combat or the combat phase ends,
/// whichever comes first. See rule 506.4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttackingCreature;

impl std::ops::BitAnd<logic::Definition<events::BecomeUnblocked>> for AttackingCreature {
    type Output = logic::Definition<events::BecomeUnblocked>;
    /// The creature of 509.1h must be an attacking creature when the definition holds.
    fn bitand(self, rhs: logic::Definition<events::BecomeUnblocked>) -> Self::Output {
        rhs & card_text::attacking().of(events::BecomeUnblocked::CREATURE)
    }
}
