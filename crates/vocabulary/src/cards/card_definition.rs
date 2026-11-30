use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Component;

use crate::abilities;
use crate::cards;
use crate::counters;
use crate::effects;
use crate::keywords;

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct CardDefinition {
    pub name: cards::CardName,
    pub cost: cards::Cost,
    pub type_line: cards::TypeLine,
    pub power_toughness: Option<cards::PowerToughness>,
    pub text: Vec<abilities::Ability>,
}

impl CardDefinition {
    #[must_use]
    pub fn from_artifact(name: impl Into<cards::CardName>, cost: cards::Cost) -> Self {
        Self {
            name: name.into(),
            cost,
            type_line: cards::TypeLine {
                supertypes: Vec::new(),
                types: vec![cards::CardType::Artifact],
                subtypes: Vec::new(),
            },
            power_toughness: None,
            text: Vec::new(),
        }
    }

    #[must_use]
    pub fn from_enchantment(name: impl Into<cards::CardName>, cost: cards::Cost) -> Self {
        Self {
            name: name.into(),
            cost,
            type_line: cards::TypeLine {
                supertypes: Vec::new(),
                types: vec![cards::CardType::Enchantment],
                subtypes: Vec::new(),
            },
            power_toughness: None,
            text: Vec::new(),
        }
    }
}

#[atomic_delegates]
impl CardDefinition {
    #[must_use]
    pub fn abilities<const N: usize>(self, list: [abilities::Ability; N]) -> Self {}

    #[must_use]
    pub fn spell(self, effect: effects::Effect) -> Self {}

    #[must_use]
    pub fn triggered(self, ability: abilities::TriggeredAbility) -> Self {}

    #[must_use]
    pub fn colors(&self) -> Vec<cards::Color> {}

    #[must_use]
    pub fn spell_ability(&self) -> Option<&effects::Effect> {}

    pub fn triggered_abilities(&self) -> impl Iterator<Item = &abilities::TriggeredAbility> {}

    pub fn activated_abilities(&self) -> impl Iterator<Item = &abilities::ActivatedAbility> {}

    pub fn continuous_abilities(&self) -> impl Iterator<Item = &abilities::Continuous> {}

    pub fn keywords(&self) -> impl Iterator<Item = keywords::Keyword> + '_ {}

    #[must_use]
    pub fn has_mana_ability(&self) -> bool {}

    #[must_use]
    pub fn enters_tapped(&self) -> bool {}

    #[must_use]
    pub fn enters_with_counters(&self) -> impl Iterator<Item = counters::CounterAmount> + '_ {}

    #[must_use]
    pub fn with_card(self, module: &'static str) -> Self {}

    #[must_use]
    pub fn enchant(&self) -> Option<effects::Filter> {}
}

#[rustfmt::skip]
impl CardDefinition {
    #[must_use]
    pub fn has_keyword(&self, keyword: &keywords::Keyword) -> bool { self.keywords().any(|candidate| candidate == *keyword) }

    #[must_use]
    pub fn at(self, trigger: impl Into<abilities::Trigger>, effect: effects::Effect) -> Self { self.whenever(trigger, effect) }

    #[must_use]
    pub fn when(self, trigger: impl Into<abilities::Trigger>, effect: effects::Effect) -> Self { self.whenever(trigger, effect) }

    #[must_use]
    pub fn whenever(self, trigger: impl Into<abilities::Trigger>, effect: effects::Effect) -> Self { self.triggered(abilities::whenever(trigger, effect)) }
}

impl CardDefinition {
    #[must_use]
    pub fn keyword(mut self, keyword: keywords::Keyword) -> Self {
        self.text.push(abilities::Ability::from(keyword));
        self
    }

    #[must_use]
    pub fn supertype(mut self, supertype: cards::Supertype) -> Self {
        self.type_line.supertypes.push(supertype);
        self
    }

    #[must_use]
    pub fn subtype(mut self, subtype: cards::SubtypeId) -> Self {
        self.type_line.subtypes.push(subtype);
        self
    }

    #[must_use]
    pub fn with_enters_tapped(mut self) -> Self {
        self.text.push(abilities::Ability::from(
            abilities::Replacement::EntersTapped,
        ));
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::abilities;
    use crate::cards;
    use crate::creature;
    use crate::effects;
    use crate::events;
    use crate::keywords;
    use crate::statics;

    #[test]
    fn test_usage() {
        let bears = cards::creature(
            "Grizzly Bears",
            cards::Cost {
                generic: 1,
                green: 1,
                ..cards::Cost::default()
            },
            cards::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        assert_eq!(bears.type_line.types, vec![cards::CardType::Creature]);
        assert_eq!(bears.colors(), vec![cards::Color::Green]);
        let indestructible =
            keywords::Keyword::from_plain(keywords::KeywordId("test/indestructible"), |_| {
                Vec::new()
            });
        let myr = cards::artifact_creature(
            "Darksteel Myr",
            cards::Cost {
                generic: 3,
                ..cards::Cost::default()
            },
            cards::PowerToughness {
                power: 0,
                toughness: 1,
            },
        )
        .keyword(indestructible.clone());
        assert_eq!(myr.keywords().collect::<Vec<_>>(), vec![indestructible]);
        let spell = cards::instant("Murder", cards::Cost::default())
            .spell(effects::destroy(effects::target(1, creature())));
        assert_eq!(
            spell.spell_ability(),
            Some(&effects::destroy(effects::target(1, creature())))
        );
    }

    #[test]
    fn card_macro_lists_one_ability_per_line() {
        let vigilant =
            keywords::Keyword::from_plain(keywords::KeywordId("test/vigilance"), |_| Vec::new());
        let definition = cards::creature(
            "Grizzly Bears",
            cards::Cost {
                generic: 1,
                green: 1,
                ..cards::Cost::default()
            },
            cards::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .abilities([
            abilities::Ability::from(vigilant.clone()),
            abilities::Ability::from(statics::all(creature()).gain(vigilant.clone())),
        ]);
        assert_eq!(
            definition.keywords().collect::<Vec<_>>(),
            vec![vigilant.clone()]
        );
        assert_eq!(definition.triggered_abilities().count(), 0);
        let continuous = definition.continuous_abilities().collect::<Vec<_>>();
        assert_eq!(continuous.len(), 1);
        assert_eq!(
            continuous[0].modification,
            effects::Modification::Characteristic(effects::Layered::GainKeyword(vigilant))
        );
    }

    #[test]
    fn card_macro_accepts_zero_abilities() {
        let definition = cards::creature(
            "Grizzly Bears",
            cards::Cost {
                generic: 1,
                green: 1,
                ..cards::Cost::default()
            },
            cards::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .abilities([]);
        assert_eq!(definition.keywords().count(), 0);
        assert_eq!(definition.triggered_abilities().count(), 0);
    }

    #[test]
    fn card_macro_accepts_an_enters_tapped_replacement() {
        let definition = cards::land("Gruul Guildgate", []).with_enters_tapped();
        assert!(definition.enters_tapped());
    }

    #[test]
    #[should_panic(expected = "write one RestrictionId by hand")]
    fn card_macro_rejects_two_cants_on_one_event() {
        let definition = cards::creature(
            "Test Double Cant",
            cards::Cost {
                generic: 2,
                ..cards::Cost::default()
            },
            cards::PowerToughness {
                power: 1,
                toughness: 1,
            },
        )
        .abilities([
            abilities::Ability::from(
                statics::all(creature()).cant::<events::Draw>(events::Draw::PLAYER),
            ),
            abilities::Ability::from(
                statics::all(creature()).cant::<events::Draw>(events::Draw::PLAYER),
            ),
        ])
        .with_card("card_definition::tests");
        assert_eq!(definition.continuous_abilities().count(), 2);
    }
}
