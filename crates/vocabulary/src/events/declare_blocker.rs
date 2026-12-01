use crate::logic;
use crate::logic::event::Event;
use crate::terms;
use atomic_delegate_macros::atomic_delegate;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

pub const CREATURE: logic::RestrictionId = logic::RestrictionId::rule("509.1a/creature");
pub const CONTROLS: logic::RestrictionId = logic::RestrictionId::rule("509.1a/controls");
pub const UNTAPPED: logic::RestrictionId = logic::RestrictionId::rule("509.1a/untapped");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct DeclareBlocker {
    #[arg]
    pub blocker: Entity,
    #[arg]
    pub attacker: Entity,
}

impl Event for DeclareBlocker {
    const ID: terms::EventId = terms::EventId("509.1a/declare-blocker");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::BLOCKER);

    #[atomic_delegate(DeclareBlocker, Event)]
    fn restrictions() -> Vec<terms::Restriction> {}
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;
    use std::collections::HashSet;

    use crate::events;

    use super::CONTROLS;
    use super::CREATURE;
    use super::DeclareBlocker;
    use super::UNTAPPED;

    #[test]
    fn test_usage() {
        assert_eq!(DeclareBlocker::ID, terms::EventId("509.1a/declare-blocker"));
        assert_eq!(
            DeclareBlocker::HOLDER,
            terms::ArgRef::Arg(DeclareBlocker::BLOCKER)
        );
        let restrictions = DeclareBlocker::restrictions();
        assert_eq!(restrictions.len(), 3);
        assert_eq!(restrictions[0].id, CREATURE);
        assert_eq!(
            restrictions[0].condition,
            card_text::has::<terms::Creature>().of(DeclareBlocker::BLOCKER)
        );
        assert_eq!(restrictions[1].id, CONTROLS);
        assert_eq!(
            restrictions[1].condition,
            card_text::has::<terms::OnBattlefield>().of(DeclareBlocker::BLOCKER)
        );
        assert_eq!(restrictions[2].id, UNTAPPED);
        assert_eq!(
            restrictions[2].condition,
            (!card_text::has::<terms::Tapped>()).of(DeclareBlocker::BLOCKER)
        );
        let event = DeclareBlocker {
            blocker: Entity::PLACEHOLDER,
            attacker: Entity::from_raw_u32(1).unwrap(),
        };
        assert_eq!(
            event.arg(DeclareBlocker::BLOCKER),
            Some(logic::ArgValue::Entity(Entity::PLACEHOLDER))
        );
        assert_eq!(
            DeclareBlocker::args(),
            &[DeclareBlocker::BLOCKER, DeclareBlocker::ATTACKER,]
        );
    }

    #[test]
    fn restriction_ids_are_unique_across_declare_rules() {
        let mut seen = HashSet::new();
        for restriction in DeclareBlocker::restrictions()
            .into_iter()
            .chain(events::DeclareAttackers::restrictions())
            .chain(events::Attack::restrictions())
        {
            assert!(
                seen.insert(restriction.id),
                "duplicate restriction id: {:?}",
                restriction.id
            );
        }
    }
}
