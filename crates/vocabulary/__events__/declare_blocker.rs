use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

use crate::players;
use crate::rules;
use crate::rules::traits::event::Event;

pub const NOT_A_CREATURE: rules::RestrictionId =
    rules::RestrictionId::rule("509.1a/not-a-creature");
pub const NOT_CONTROLLED: rules::RestrictionId =
    rules::RestrictionId::rule("509.1a/not-controlled");
pub const TAPPED: rules::RestrictionId = rules::RestrictionId::rule("509.1a/tapped");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct DeclareBlocker {
    #[arg]
    pub blocker: Entity,
    #[arg]
    pub attacker: Entity,
    #[arg]
    pub player: players::PlayerId,
}

impl Event for DeclareBlocker {
    const ID: rules::EventId = rules::EventId("509.1a/declare-blocker");
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(Self::BLOCKER);
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use bevy::prelude::Entity;

    use crate::events;
    use crate::rules;
    use crate::rules::traits::event::Event;
    use crate::rules::traits::event_args::EventArgs;

    use super::DeclareBlocker;

    #[test]
    fn test_usage() {
        use crate::players;

        assert_eq!(DeclareBlocker::ID, rules::EventId("509.1a/declare-blocker"));
        assert_eq!(
            DeclareBlocker::HOLDER,
            rules::ArgRef::Arg(DeclareBlocker::BLOCKER)
        );
        let event = DeclareBlocker {
            blocker: Entity::PLACEHOLDER,
            attacker: Entity::from_raw_u32(1).unwrap(),
            player: players::PlayerId(Entity::PLACEHOLDER),
        };
        assert_eq!(
            event.arg(DeclareBlocker::BLOCKER),
            Some(rules::ArgValue::Entity(Entity::PLACEHOLDER))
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
    fn restriction_ids_are_unique_across_declare_rules() {
        let mut seen = HashSet::new();
        for id in [
            super::NOT_A_CREATURE,
            super::NOT_CONTROLLED,
            super::TAPPED,
            events::attack::NOT_A_CREATURE,
            events::attack::NOT_CONTROLLED,
            events::attack::TAPPED,
            events::attack::SUMMONING_SICK,
        ] {
            assert!(seen.insert(id), "duplicate restriction id: {id:?}");
        }
    }
}
