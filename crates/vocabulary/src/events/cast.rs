use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the caster does not have priority (CR 601.2a).
pub const NO_PRIORITY: logic::RestrictionId = logic::RestrictionId::rule("601.2a/no-priority");
/// Restriction: the card is not in the zone a normal cast allows (CR 601.2 "usually the hand";
/// CR 601.3 allows an effect to permit casting from another zone).
pub const NOT_IN_HAND: logic::RestrictionId = logic::RestrictionId::rule("601.2a/not-in-hand");
/// Restriction: the caster does not own the card (CR 601.2a).
pub const NOT_OWNED: logic::RestrictionId = logic::RestrictionId::rule("601.2a/not-owned");
/// Restriction: the card is a land (CR 601.2a).
pub const NOT_A_LAND: logic::RestrictionId = logic::RestrictionId::rule("601.2a/not-a-land");
/// Restriction: a sorcery is cast outside a main phase with an empty stack (CR 601.2a).
pub const SORCERY_TIMING: logic::RestrictionId =
    logic::RestrictionId::rule("601.2a/sorcery-timing");

/// The CR 601.2a cast game action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Cast {
    #[arg]
    pub spell: Entity,
    #[arg(would_be_controller)]
    pub caster: terms::PlayerId,
}

impl Event for Cast {
    const ID: terms::EventId = terms::EventId("601.2a/cast");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::CASTER);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use super::Cast;

    #[test]
    fn cast_args_are_bound() {
        assert_eq!(Cast::ID, terms::EventId("601.2a/cast"));
        assert_eq!(Cast::HOLDER, terms::ArgRef::Arg(Cast::CASTER));
        assert_eq!(Cast::args(), &[Cast::SPELL, Cast::CASTER,]);
    }
}
