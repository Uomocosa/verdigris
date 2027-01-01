use crate::events;
use crate::logic;
use crate::logic::event::Event;
use crate::terms;

/// One event named by its id, with its named arguments: what crosses into a
/// WASM rule and what a rule's outcome can announce (119.3, 104.3).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EventById {
    pub id: terms::EventId,
    pub args: Vec<(terms::ArgId, logic::ArgValue)>,
}

#[rustfmt::skip]
impl EventById {
    /// 104.3: this player loses the game.
    #[must_use]
    pub fn lose_game(player: terms::PlayerId) -> Self {
        Self {
            id: events::LoseGame::ID,
            args: vec![(events::LoseGame::PLAYER, logic::ArgValue::Player(player))],
        }
    }

    /// 119.3: this player loses this much life.
    #[must_use]
    pub fn lose_life(player: terms::PlayerId, amount: u32) -> Self {
        Self {
            id: events::LoseLife::ID,
            args: vec![
                (events::LoseLife::PLAYER, logic::ArgValue::Player(player)),
                (events::LoseLife::AMOUNT, logic::ArgValue::Amount(amount)),
            ],
        }
    }

    /// Removing `amount` counters of `kind` from `recipient` (122.3).
    #[must_use]
    pub fn remove_counters(
        recipient: bevy::prelude::Entity,
        kind: terms::CounterId,
        amount: u32,
    ) -> Self {
        Self {
            id: events::RemoveCounters::ID,
            args: vec![
                (
                    events::RemoveCounters::RECIPIENT,
                    logic::ArgValue::Entity(recipient),
                ),
                (
                    events::RemoveCounters::KIND,
                    logic::ArgValue::Counter(kind),
                ),
                (
                    events::RemoveCounters::AMOUNT,
                    logic::ArgValue::Amount(amount),
                ),
                (
                    events::RemoveCounters::CAUSE,
                    logic::ArgValue::Event(events::RemoveCounters::ID),
                ),
            ],
        }
    }

    /// The value of one named argument, if the event carries it.
    #[must_use]
    pub fn arg(&self, id: terms::ArgId) -> Option<&logic::ArgValue> {
        self.args.iter().find(|(named, _)| *named == id).map(|(_, value)| value)
    }

    /// This event's player, when it names one.
    #[must_use]
    pub fn player(&self) -> Option<terms::PlayerId> {
        self.args.iter().find_map(|(_, value)| value.player())
    }

    /// This event's amount, when it names one.
    #[must_use]
    pub fn amount(&self) -> Option<u32> {
        self.args.iter().find_map(|(_, value)| value.amount())
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::events;
    use crate::logic::ArgValue;
    use crate::logic::event::Event;
    use crate::terms;

    use super::EventById;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let life_loss = EventById::lose_life(player, 3);
        assert_eq!(life_loss.id, events::LoseLife::ID);
        assert_eq!(life_loss.player(), Some(player));
        assert_eq!(life_loss.amount(), Some(3));
        assert_eq!(
            life_loss.arg(events::LoseLife::AMOUNT).map(ArgValue::amount),
            Some(Some(3))
        );
        let game_loss = EventById::lose_game(player);
        assert_eq!(game_loss.id, events::LoseGame::ID);
        assert_eq!(game_loss.player(), Some(player));
        assert_eq!(game_loss.amount(), None);
    }
}
