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
    pub origin_entity: Entity,
    pub definition: Option<cards::CardDefinition>,
    pub current_power_toughness: Option<cards::PowerToughness>,
    pub current_characteristics: Option<Box<cards::Characteristics>>,
    pub cost_now: Option<Vec<cards::ManaSymbol>>,
    pub counters: counters::Counters,
    pub visibility: CardVisibility,
    pub attacking_seat: Option<u32>,
    pub blocking_id: Option<u64>,
    tapped: bool,
    playable: bool,
}

impl CardSnapshot {
    #[must_use]
    pub fn from_engine(
        entity: Entity,
        definition: Option<cards::CardDefinition>,
        current_power_toughness: Option<cards::PowerToughness>,
        current_characteristics: Option<Box<cards::Characteristics>>,
        cost_now: Option<Vec<cards::ManaSymbol>>,
        held: Option<&counters::Counters>,
        visibility: CardVisibility,
        tapped: bool,
        playable: bool,
    ) -> Self {
        let held_counters = held.cloned().unwrap_or_default();
        Self {
            entity,
            origin_entity: entity,
            definition,
            current_power_toughness,
            current_characteristics,
            cost_now,
            counters: held_counters,
            visibility,
            attacking_seat: None,
            blocking_id: None,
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
    pub fn counter_labels(&self) -> Vec<CounterSnapshot> {}

    #[must_use]
    pub fn is_buffed(&self) -> bool {}

    #[must_use]
    pub fn is_weakened(&self) -> bool {}

    #[must_use]
    pub fn is_land(&self) -> bool {}

    #[must_use]
    pub fn is_instant(&self) -> bool {}

    #[must_use]
    pub fn is_creature(&self) -> bool {}

    #[must_use]
    pub fn has_mana_ability(&self) -> bool {}

    #[must_use]
    pub fn current_type_line(&self) -> String {}

    #[must_use]
    pub fn colors(&self) -> Vec<cards::Color> {}

    #[must_use]
    pub fn keywords_now(&self) -> Vec<verdigris_rule_engine::keywords::Keyword> {}

    #[must_use]
    pub fn gained_keywords(&self) -> Vec<verdigris_rule_engine::keywords::Keyword> {}

    #[must_use]
    pub fn lost_keywords(&self) -> Vec<verdigris_rule_engine::keywords::Keyword> {}

    #[must_use]
    pub fn power_toughness(&self) -> Option<cards::PowerToughness> {}

    #[must_use]
    pub fn mana_cost(&self) -> Vec<cards::ManaSymbol> {}

    #[must_use]
    pub fn type_line(&self) -> String {}
}

#[rustfmt::skip]
impl CardSnapshot {
    #[must_use] pub fn has_flash(&self) -> bool { self.keywords_now().contains(&verdigris_rule_engine::keywords::flash()) }
    #[must_use] pub fn name(&self) -> &str { self.definition.as_ref().map_or("", |definition| definition.name.as_str()) }
    #[must_use] pub fn printed_power_toughness(&self) -> Option<cards::PowerToughness> { self.definition.as_ref().and_then(|definition| definition.power_toughness) }
    #[must_use] pub const fn is_tapped(&self) -> bool { self.tapped }
    #[must_use] pub const fn is_playable(&self) -> bool { self.playable }
}

impl CardSnapshot {
    #[must_use]
    pub const fn with_tapped(mut self, tapped: bool) -> Self {
        self.tapped = tapped;
        self
    }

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

#[atomic_delegates]
impl CardSnapshot {
    pub(crate) const fn hidden_id(entity: Entity) -> Entity {}
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::HAND;
    use verdigris_rule_engine::MINUS_ONE_MINUS_ONE;
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::cards;
    use verdigris_rule_engine::counters;

    use bevy::prelude::Entity;

    use crate::{CardVisibility, CounterSnapshot, EngineHost};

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
        let current = bears.current_characteristics.as_ref().expect("current characteristics");
        assert_eq!(current.types, vec![cards::CardType::Creature]);
        assert_eq!(current.colors, vec![cards::Color::Green]);
        assert_eq!(bears.current_type_line(), bears.type_line());
        assert_eq!(bears.colors(), bears.colors());
        assert_eq!(bears.cost_now, Some(bears.mana_cost()));
        assert_eq!(bears.gained_keywords(), Vec::new());
        assert_eq!(bears.lost_keywords(), Vec::new());
        let forest = cards.iter().find(|card| card.name() == "Forest").expect("Forest in hand");
        assert_eq!(forest.cost_now, None, "a land has no cost now");
        assert!(forest.is_land());
    }

    #[test]
    fn counter_labels_use_printed_names() {
        assert_eq!(CardSnapshot::counter_label(&PLUS_ONE_PLUS_ONE), "+1/+1");
        assert_eq!(CardSnapshot::counter_label(&MINUS_ONE_MINUS_ONE), "-1/-1");
        assert_eq!(CardSnapshot::counter_label(&counters::POISON), "Poison");
    }

    #[test]
    fn from_engine_sets_playability_tap_and_counters() {
        let definition = (verdigris_rule_engine::testing::GRIZZLY_BEARS.definition)();
        let plain = CardSnapshot::from_engine(
            Entity::PLACEHOLDER,
            Some(definition.clone()),
            None,
            None,
            None,
            None,
            CardVisibility::Front,
            false,
            false,
        );
        assert!(!plain.is_playable());
        assert!(!plain.is_tapped());
        let mut held = counters::Counters::default();
        held.add(PLUS_ONE_PLUS_ONE, 2);
        let prepared = CardSnapshot::from_engine(
            Entity::PLACEHOLDER,
            Some(definition),
            None,
            None,
            None,
            Some(&held),
            CardVisibility::Front,
            true,
            true,
        );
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
