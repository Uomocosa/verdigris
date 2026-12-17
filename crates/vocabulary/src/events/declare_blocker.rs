use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the blocker is not a creature (CR 509.1a).
pub const NOT_A_CREATURE: logic::RestrictionId =
    logic::RestrictionId::rule("509.1a/not-a-creature");
/// Restriction: the defending player does not control the blocker (CR 509.1a).
pub const NOT_CONTROLLED: logic::RestrictionId =
    logic::RestrictionId::rule("509.1a/not-controlled");
/// Restriction: the blocker is tapped (CR 509.1a).
pub const TAPPED: logic::RestrictionId = logic::RestrictionId::rule("509.1a/tapped");

/// The CR 509.1a game action of declaring one blocker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct DeclareBlocker {
    #[arg]
    pub blocker: Entity,
    #[arg]
    pub attacker: Entity,
    #[arg]
    pub player: terms::PlayerId,
}

impl Event for DeclareBlocker {
    const ID: terms::EventId = terms::EventId("509.1a/declare-blocker");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::BLOCKER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::DeclareBlocker;

    #[test]
    fn declare_blocker_args_are_bound() {
        assert_eq!(DeclareBlocker::ID, terms::EventId("509.1a/declare-blocker"));
        assert_eq!(
            DeclareBlocker::HOLDER,
            terms::ArgRef::Arg(DeclareBlocker::BLOCKER)
        );
        let event = DeclareBlocker {
            blocker: Entity::PLACEHOLDER,
            attacker: Entity::from_raw_u32(1).unwrap(),
            player: terms::PlayerId(Entity::PLACEHOLDER),
        };
        assert_eq!(
            event.arg(DeclareBlocker::BLOCKER),
            Some(logic::ArgValue::Entity(Entity::PLACEHOLDER))
        );
        assert_eq!(
            DeclareBlocker::args(),
            &[
                DeclareBlocker::BLOCKER,
                DeclareBlocker::ATTACKER,
                DeclareBlocker::PLAYER,
            ]
        );
    }
}
