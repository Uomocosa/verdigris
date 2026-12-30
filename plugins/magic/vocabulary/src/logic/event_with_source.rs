use bevy::prelude::Entity;

use crate::events;
use crate::logic;
use crate::logic::event::Event;
use crate::logic::event_args::EventArgs;
use crate::terms;

/// A game event viewed while a trigger is checked, with the ability's source bound as `THIS`.
///
/// A trigger's subject is checked against an `AbilityContext` (so `THIS` is the ability's source),
/// while its definition is checked against the triggering event (so event roles are available).
/// This view carries both, letting a definition ask whether an event role is `THIS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EventWithSource<E> {
    pub event: E,
    pub source: Entity,
    /// 607.1: the linked pair of the ability being checked, if it is in one.
    pub pair: Option<terms::LinkPair>,
}

impl<E: EventArgs> EventArgs for EventWithSource<E> {
    fn arg(&self, id: terms::ArgId) -> Option<logic::ArgValue> {
        if id == events::AbilityContext::SPELL_OR_ABILITY {
            Some(logic::ArgValue::Entity(self.source))
        } else {
            self.event.arg(id)
        }
    }

    #[rustfmt::skip]
    fn link_pair(&self) -> Option<terms::LinkPair> { self.pair }

    #[rustfmt::skip]
    fn args() -> &'static [terms::ArgId] { E::args() }
}

impl<E: Event> Event for EventWithSource<E> {
    const ID: terms::EventId = E::ID;
    const HOLDER: terms::ArgRef = E::HOLDER;

    #[rustfmt::skip]
    fn event_id(&self) -> terms::EventId { self.event.event_id() }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use super::EventWithSource;

    #[test]
    fn test_usage() {
        let block = events::DeclareBlocker {
            blocker: Entity::from_raw_u32(1).unwrap(),
            attacker: Entity::from_raw_u32(2).unwrap(),
            player: terms::PlayerId(Entity::from_raw_u32(3).unwrap()),
        };
        let source = Entity::from_raw_u32(4).unwrap();
        let checked = EventWithSource {
            event: block,
            source,
            pair: None,
        };
        assert_eq!(
            checked.arg(events::AbilityContext::SPELL_OR_ABILITY),
            Some(logic::ArgValue::Entity(source))
        );
        assert_eq!(
            checked.arg(events::DeclareBlocker::ATTACKER),
            Some(logic::ArgValue::Entity(block.attacker))
        );
        assert_eq!(
            EventWithSource::<events::DeclareBlocker>::ID,
            events::DeclareBlocker::ID
        );
    }
}
