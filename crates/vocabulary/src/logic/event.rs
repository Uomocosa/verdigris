use crate::logic;
use crate::logic::event_args::EventArgs;
use crate::terms;
use bevy::prelude::Entity;

/// A named game event that spell and ability rules can refer to.
pub trait Event: EventArgs + Clone + Send + Sync + 'static {
    const ID: terms::EventId;
    const HOLDER: terms::ArgRef;
    #[must_use]
    fn restrictions() -> Vec<terms::Restriction> {
        Vec::new()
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
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use crate::events;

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
        };
        assert_eq!(event.affected(), vec![recipient]);
    }
}
