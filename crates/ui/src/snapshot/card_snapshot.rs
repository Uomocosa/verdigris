use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::cards;
use verdigris_rule_engine::testing;
use verdigris_rule_engine::zones;

use crate::CardVisibility;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardSnapshot {
    pub entity: Entity,
    pub name: String,
    pub tapped: bool,
    pub is_land: bool,
    pub power_toughness: Option<cards::PowerToughness>,
    pub visibility: CardVisibility,
    pub playable: bool,
}

#[atomic_delegates]
impl CardSnapshot {
    #[must_use]
    pub fn from_zone(
        game: &mut testing::MockGame,
        owner: testing::TestPlayer,
        zone: impl Into<zones::ZoneName>,
        viewer: testing::TestPlayer,
    ) -> Vec<Self> {
    }
}

#[atomic_delegates]
impl CardSnapshot {
    #[must_use]
    pub fn click_action(
        &self,
        zone: impl Into<zones::ZoneName>,
        is_acting_player: bool,
    ) -> Option<actions::Action> {
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::HAND;

    use crate::EngineHost;

    use super::CardSnapshot;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        let cards = CardSnapshot::from_zone(&mut host.game, player, HAND, player);

        assert_eq!(cards.len(), 7);
        assert!(cards.iter().all(|card| !card.tapped));
        assert!(cards.iter().all(|card| card.name == "Forest" || card.name == "Grizzly Bears"));
        assert_eq!(cards.iter().filter(|card| card.is_land).count(), 4);
    }
}
