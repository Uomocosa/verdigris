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
    use std::collections::HashSet;

    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::DeclareBlocker;
    use super::NOT_A_CREATURE;
    use super::NOT_CONTROLLED;
    use super::TAPPED;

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
    #[test]
    fn declare_blocker_restriction_ids_are_unique_across_declare_rules() {
        let mut seen = HashSet::new();
        for id in [
            NOT_A_CREATURE,
            NOT_CONTROLLED,
            TAPPED,
            events::attack::NOT_A_CREATURE,
            events::attack::NOT_CONTROLLED,
            events::attack::TAPPED,
            events::attack::SUMMONING_SICK,
        ] {
            assert!(seen.insert(id), "duplicate restriction id: {id:?}");
        }
    }
}
