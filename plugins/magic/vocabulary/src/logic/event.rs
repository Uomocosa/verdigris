use crate::logic;
use crate::logic::event_args::EventArgs;
use crate::terms;

use bevy::prelude::Entity;

/// A named game event that spell and ability rules can refer to.
pub trait Event: EventArgs + Clone + Send + Sync + 'static {
    const ID: terms::EventId;
    const HOLDER: terms::ArgRef;
    /// The moment an event of this type happens, to its holder: the definition a
    /// `#[definition]` body starts from (`events::Attack::happens()`). Not
    /// `happened(..)`, which asks whether such an event happened in the past.
    #[must_use]
    fn happens() -> logic::Definition<Self>
    where
        Self: logic::RoleSet,
    {
        logic::Definition::from(logic::Condition::EventIs(Self::ID, Self::HOLDER))
    }
    /// The id of this event, including a view over a recorded event.
    #[must_use]
    fn event_id(&self) -> terms::EventId {
        Self::ID
    }
    #[must_use]
    fn affected(&self) -> Vec<Entity> {
        Self::args()
            .iter()
            .filter_map(|id| match self.arg(*id) {
                Some(logic::ArgValue::Player(player)) => Some(*player),
                _ => None,
            })
            .collect()
    }

    /// The individual events one instruction performs. An event is normally already individual;
    /// an instruction to draw several cards performs one card draw per event.
    #[must_use]
    fn individual_events(&self) -> Vec<Self> {
        vec![self.clone()]
    }

    /// 614.1c/d. This event with one entering modification applied, if it applies.
    #[must_use]
    fn modified(&self, _modification: &terms::EnteringModification) -> Option<Self> {
        None
    }

    /// 614.1c/122.6. The counters this entering event already carries, from its own
    /// instruction and from entering modifications applied so far. A replacement
    /// that changes that number (702.150a) reads them here.
    #[must_use]
    fn entering_counters(&self) -> Vec<terms::CounterAmount> {
        Vec::new()
    }

    /// 614.1c/122.6. This entering event carrying `counters` instead of its own.
    #[must_use]
    fn with_entering_counters(&self, _counters: Vec<terms::CounterAmount>) -> Option<Self> {
        None
    }

    /// 615.6/120.4b. This event with `prevented` damage prevented, if prevention applies to it.
    #[must_use]
    fn prevented(&self, _prevented: u32) -> Option<Self> {
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::RESOLUTION_CAUSE;
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = events::LoseGame { player };
        assert_eq!(
            event.arg(events::LoseGame::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(event.affected(), vec![*player]);
        assert_eq!(events::LoseGame::ID, terms::EventId("104.3/lose-game"));
        assert_eq!(
            event.modified(&terms::EnteringModification::EntersTapped),
            None
        );
        assert_eq!(event.prevented(1), None);
    }

    #[test]
    fn lose_game_holder_is_the_player() {
        assert_eq!(
            events::LoseGame::HOLDER,
            terms::ArgRef::Arg(events::LoseGame::PLAYER)
        );
    }

    #[test]
    fn deal_damage_affects_its_recipient_only() {
        let source = Entity::from_raw_u32(1).unwrap();
        let recipient = Entity::from_raw_u32(2).unwrap();
        let event = events::DealDamage {
            source,
            recipient,
            amount: 1,
            cause: RESOLUTION_CAUSE,
        };
        assert_eq!(event.affected(), vec![recipient]);
    }
}
