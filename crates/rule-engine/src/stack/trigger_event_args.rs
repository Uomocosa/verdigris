use magic_vocabulary::logic::{self, event::Event};
use magic_vocabulary::terms::{ArgId, EventId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggerEventArgs {
    pub event: EventId,
    pub args: Vec<(ArgId, logic::ArgValue)>,
}

impl Default for TriggerEventArgs {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl<E: Event> From<&E> for TriggerEventArgs {
    fn from(event: &E) -> Self {
        Self {
            event: E::ID,
            args: E::args()
                .iter()
                .copied()
                .filter_map(|id| event.arg(id).map(|value| (id, value)))
                .collect(),
        }
    }
}

#[rustfmt::skip]
impl TriggerEventArgs {
    pub const EMPTY: Self = Self { event: EventId(""), args: Vec::new() };

    #[must_use]
    pub fn arg(&self, id: ArgId) -> Option<logic::ArgValue> {
        self.args.iter().find(|(found, _)| *found == id).map(|(_, value)| value.clone())
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::events;
    use crate::stack;
    use magic_vocabulary::logic;
    use magic_vocabulary::logic::event::Event;
    use magic_vocabulary::terms;

    #[test]
    fn test_usage() {
        let attacker = Entity::from_raw_u32(1).unwrap();
        let player = terms::PlayerId(Entity::from_raw_u32(2).unwrap());
        let attack = events::Attack { attacker, player };
        let args = stack::TriggerEventArgs::from(&attack);
        assert_eq!(args.event, events::Attack::ID);
        assert_eq!(
            args.arg(events::Attack::ATTACKER),
            Some(logic::ArgValue::Entity(attacker))
        );
        assert_eq!(
            args.arg(events::Attack::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(args.arg(events::DeclareBlocker::BLOCKER), None);
        assert_eq!(
            stack::TriggerEventArgs::default(),
            stack::TriggerEventArgs::EMPTY
        );
    }
}
