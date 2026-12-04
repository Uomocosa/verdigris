use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::cards;
use verdigris_rule_engine::testing;
use verdigris_rule_engine::zones;

use crate::{CardVisibility, CounterSnapshot};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardSnapshot {
    pub entity: Entity,
    pub name: String,
    pub tapped: bool,
    pub is_land: bool,
    pub power_toughness: Option<cards::PowerToughness>,
    pub mana_cost: Vec<cards::ManaSymbol>,
    pub type_line: String,
    pub rules_text: Vec<String>,
    pub colors: Vec<cards::Color>,
    pub base_power_toughness: Option<cards::PowerToughness>,
    pub counters: Vec<CounterSnapshot>,
    pub visibility: CardVisibility,
    pub playable: bool,
}

#[atomic_delegates]
impl CardSnapshot {
    #[must_use]
    pub fn from_zone(
        game: &mut testing::MockGame,
        owner: testing::TestPlayer,
        zone: zones::Zone,
        viewer: testing::TestPlayer,
    ) -> Vec<Self> {
    }
}

#[atomic_delegates]
impl CardSnapshot {
    #[must_use]
    pub fn click_action(
        &self,
        zone: zones::Zone,
        is_acting_player: bool,
    ) -> Option<actions::Action> {
    }
}

#[atomic_delegates]
impl CardSnapshot {
    #[must_use]
    pub(crate) fn rules_text(name: &str) -> Vec<String> {}
}

#[rustfmt::skip]
impl CardSnapshot {
    #[must_use]
    pub(crate) fn type_line(line: &cards::TypeLine) -> String { line.to_string() }
}

impl CardSnapshot {
    #[must_use]
    pub(crate) fn counter_label(id: &str) -> String {
        match id {
            "122.1a/plus-one-plus-one" => "+1/+1".to_owned(),
            "122.1a/minus-one-minus-one" => "-1/-1".to_owned(),
            "122.1f/poison" => "Poison".to_owned(),
            other => other.rsplit('/').next().unwrap_or(other).to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::HAND;
    use verdigris_rule_engine::MINUS_ONE_MINUS_ONE;
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::cards;
    use verdigris_rule_engine::counters;

    use crate::{CounterSnapshot, EngineHost};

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
        let bears =
            cards.iter().find(|card| card.name == "Grizzly Bears").expect("Grizzly Bears in hand");
        assert_eq!(
            bears.mana_cost,
            vec![cards::ManaSymbol::Generic(1), cards::ManaSymbol::Green]
        );
        assert_eq!(bears.type_line, "Creature — Bear");
        assert_eq!(
            bears.base_power_toughness,
            Some(cards::PowerToughness {
                power: 2,
                toughness: 2,
            })
        );
        assert_eq!(bears.counters, Vec::<CounterSnapshot>::new());
    }

    #[test]
    fn counter_labels_use_printed_names() {
        assert_eq!(CardSnapshot::counter_label(&PLUS_ONE_PLUS_ONE), "+1/+1");
        assert_eq!(CardSnapshot::counter_label(&MINUS_ONE_MINUS_ONE), "-1/-1");
        assert_eq!(CardSnapshot::counter_label(&counters::POISON), "Poison");
    }
}
