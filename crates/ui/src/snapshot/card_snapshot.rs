use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::cards;
use verdigris_rule_engine::counters;
use verdigris_rule_engine::testing;
use verdigris_rule_engine::zones;

use crate::{CardVisibility, CounterSnapshot};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardSnapshot {
    pub entity: Entity,
    pub definition: cards::CardDefinition,
    pub current_power_toughness: Option<cards::PowerToughness>,
    pub counters: counters::Counters,
    pub visibility: CardVisibility,
    tapped: bool,
    playable: bool,
}

impl CardSnapshot {
    #[must_use]
    pub(crate) fn from_engine(
        entity: Entity,
        definition: cards::CardDefinition,
        current_power_toughness: Option<cards::PowerToughness>,
        held: Option<&counters::Counters>,
        visibility: CardVisibility,
        tapped: bool,
        playable: bool,
    ) -> Self {
        let held_counters = held.cloned().unwrap_or_default();
        Self {
            entity,
            definition,
            current_power_toughness,
            counters: held_counters,
            visibility,
            tapped,
            playable,
        }
    }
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

    #[must_use]
    pub fn rules_text(&self) -> Vec<String> {}

    #[must_use]
    pub fn counter_labels(&self) -> Vec<CounterSnapshot> {}

    #[must_use]
    pub fn is_buffed(&self) -> bool {}

    #[must_use]
    pub fn is_weakened(&self) -> bool {}
}

#[rustfmt::skip]
impl CardSnapshot {
    #[must_use] pub fn name(&self) -> &str { self.definition.name.as_str() }
    #[must_use] pub fn is_land(&self) -> bool { self.definition.type_line.types.contains(&cards::CardType::Land) }
    #[must_use] pub fn is_creature(&self) -> bool { self.definition.type_line.types.contains(&cards::CardType::Creature) }
    #[must_use] pub fn mana_cost(&self) -> Vec<cards::ManaSymbol> { self.definition.cost.printed_symbols() }
    #[must_use] pub fn type_line(&self) -> String { self.definition.type_line.to_string() }
    #[must_use] pub fn colors(&self) -> Vec<cards::Color> { self.definition.colors() }
    #[must_use] pub const fn printed_power_toughness(&self) -> Option<cards::PowerToughness> { self.definition.power_toughness }
    #[must_use] pub fn power_toughness(&self) -> Option<cards::PowerToughness> { self.current_power_toughness.or_else(|| self.printed_power_toughness()) }
    #[must_use] pub const fn is_tapped(&self) -> bool { self.tapped }
    #[must_use] pub const fn is_playable(&self) -> bool { self.playable }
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

    use crate::testing::PreviewCard;
    use crate::{CounterSnapshot, EngineHost};

    use super::CardSnapshot;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        let cards = CardSnapshot::from_zone(&mut host.game, player, HAND, player);

        assert_eq!(cards.len(), 7);
        assert!(cards.iter().all(|card| !card.is_tapped()));
        assert!(cards.iter().all(|card| card.name() == "Forest" || card.name() == "Grizzly Bears"));
        assert_eq!(cards.iter().filter(|card| card.is_land()).count(), 4);
        let bears = cards
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("Grizzly Bears in hand");
        assert_eq!(
            bears.mana_cost(),
            vec![cards::ManaSymbol::Generic(1), cards::ManaSymbol::Green]
        );
        assert_eq!(bears.type_line(), "Creature — Bear");
        assert_eq!(
            bears.printed_power_toughness(),
            Some(cards::PowerToughness {
                power: 2,
                toughness: 2,
            })
        );
        assert_eq!(bears.counter_labels(), Vec::<CounterSnapshot>::new());
    }

    #[test]
    fn counter_labels_use_printed_names() {
        assert_eq!(CardSnapshot::counter_label(&PLUS_ONE_PLUS_ONE), "+1/+1");
        assert_eq!(CardSnapshot::counter_label(&MINUS_ONE_MINUS_ONE), "-1/-1");
        assert_eq!(CardSnapshot::counter_label(&counters::POISON), "Poison");
    }

    #[test]
    fn preview_card_sets_playability_tap_and_counters() {
        let definition = (verdigris_rule_engine::testing::GRIZZLY_BEARS.definition)();
        let plain = PreviewCard::new(definition.clone()).build();
        assert!(!plain.is_playable());
        assert!(!plain.is_tapped());
        let prepared = PreviewCard::new(definition)
            .playable()
            .tapped()
            .with_counter(PLUS_ONE_PLUS_ONE, 2)
            .build();
        assert!(prepared.is_playable());
        assert!(prepared.is_tapped());
        assert_eq!(
            prepared.counter_labels(),
            vec![crate::CounterSnapshot {
                label: "+1/+1".to_owned(),
                amount: 2
            }]
        );
    }
}
