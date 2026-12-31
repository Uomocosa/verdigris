use bevy::prelude::Entity;
use verdigris_rule_engine::cards;
use verdigris_rule_engine::counters;

use crate::{CardView, CardVisibility};

pub struct PreviewCard {
    entity: Option<Entity>,
    origin: Option<Entity>,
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
            entity: None,
            origin: None,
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
    pub fn entity(mut self, entity: Entity) -> Self {
        self.entity = Some(entity);
        self
    }

    #[must_use]
    pub fn origin(mut self, origin: Entity) -> Self {
        self.origin = Some(origin);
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
    pub fn build(self) -> CardView {
        let snapshot = self.snapshot_card();
        CardView::from(&snapshot)
    }

    pub(crate) fn snapshot_card(self) -> verdigris_server::CardSnapshot {
        let mut snapshot = verdigris_server::CardSnapshot::from_engine(
            self.entity.unwrap_or(Entity::PLACEHOLDER),
            Some(self.definition),
            self.current_power_toughness,
            None,
            None,
            Some(&self.counters),
            CardVisibility::Front,
            self.tapped,
            self.playable,
        );
        snapshot.origin_entity = self.origin.unwrap_or(snapshot.entity);
        snapshot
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
        assert_eq!(card.counters[0].label, "+1/+1");
    }
}
