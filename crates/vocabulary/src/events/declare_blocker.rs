use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

pub const NOT_A_CREATURE: logic::RestrictionId =
    logic::RestrictionId::rule("509.1a/not-a-creature");
pub const NOT_CONTROLLED: logic::RestrictionId =
    logic::RestrictionId::rule("509.1a/not-controlled");
pub const TAPPED: logic::RestrictionId = logic::RestrictionId::rule("509.1a/tapped");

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
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;

    use super::DeclareBlocker;

    use bevy::prelude::Entity;
    use std::collections::HashSet;

    #[test]
    fn test_usage() {
        use crate::terms;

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
