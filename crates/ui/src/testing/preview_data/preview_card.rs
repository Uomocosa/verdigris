use bevy::prelude::Entity;
use verdigris_rule_engine::cards;
use verdigris_rule_engine::counters;

use crate::{CardSnapshot, CardVisibility};

pub struct PreviewCard {
    definition: cards::CardDefinition,
    current_power_toughness: Option<cards::PowerToughness>,
    tapped: bool,
    playable: bool,
    counters: counters::Counters,
}

impl PreviewCard {
    #[must_use]
    pub fn new(definition: cards::CardDefinition) -> Self {
        Self {
            definition,
            current_power_toughness: None,
            tapped: false,
            playable: false,
            counters: counters::Counters::default(),
        }
    }

    #[must_use]
    pub fn playable(mut self) -> Self {
        self.playable = true;
        self
    }

    #[must_use]
    pub fn tapped(mut self) -> Self {
        self.tapped = true;
        self
    }

    #[must_use]
    pub fn with_current_power_toughness(mut self, power: i32, toughness: i32) -> Self {
        self.current_power_toughness = Some(cards::PowerToughness { power, toughness });
        self
    }

    #[must_use]
    pub fn with_counter(mut self, id: counters::CounterId, amount: u32) -> Self {
        self.counters.add(id, amount);
        self
    }

    #[must_use]
    pub fn build(self) -> CardSnapshot {
        let is_tapped = self.tapped;
        CardSnapshot::from_engine(
            Entity::PLACEHOLDER,
            self.definition,
            self.current_power_toughness,
            None,
            None,
            Some(&self.counters),
            CardVisibility::Front,
            is_tapped,
            self.playable,
        )
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use super::PreviewCard;

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)())
            .playable()
            .tapped()
            .with_current_power_toughness(3, 3)
            .with_counter(PLUS_ONE_PLUS_ONE, 1)
            .build();
        assert_eq!(card.name(), "Grizzly Bears");
        assert!(card.is_buffed());
        assert!(card.is_playable());
        assert!(card.is_tapped());
        assert_eq!(card.counter_labels()[0].label, "+1/+1");
    }
}
