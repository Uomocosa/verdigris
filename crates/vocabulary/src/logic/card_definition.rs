use crate::card_text;
use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Component;

/// A card's printed parts: name, cost, type line, power and toughness, and text box.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct CardDefinition {
    pub name: terms::CardName,
    pub cost: logic::Cost,
    pub stated_colors: Vec<terms::Color>,
    pub type_line: logic::TypeLine,
    pub power_toughness: Option<terms::PowerToughness>,
    pub text: Vec<logic::Ability>,
}

impl CardDefinition {
    #[must_use]
    pub fn from_artifact(name: impl Into<terms::CardName>, cost: logic::Cost) -> Self {
        Self {
            name: name.into(),
            cost,
            stated_colors: Vec::new(),
            type_line: logic::TypeLine {
                supertypes: Vec::new(),
                types: vec![terms::CardType::Artifact],
                subtypes: Vec::new(),
            },
            power_toughness: None,
            text: Vec::new(),
        }
    }

    #[must_use]
    pub fn from_enchantment(name: impl Into<terms::CardName>, cost: logic::Cost) -> Self {
        Self {
            name: name.into(),
            cost,
            stated_colors: Vec::new(),
            type_line: logic::TypeLine {
                supertypes: Vec::new(),
                types: vec![terms::CardType::Enchantment],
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
    pub fn abilities<const N: usize>(self, list: [logic::Ability; N]) -> Self {}

    #[must_use]
    pub fn spell(self, effect: impl Into<logic::Effect>) -> Self {}

    #[must_use]
    pub fn triggered(self, ability: terms::TriggeredAbility) -> Self {}

    #[must_use]
    pub fn colors(&self) -> Vec<terms::Color> {}

    #[must_use]
    pub fn spell_ability(&self) -> Option<&logic::Effect> {}

    pub fn triggered_abilities(&self) -> impl Iterator<Item = terms::TriggeredAbility> + '_ {}

    pub fn activated_abilities(&self) -> impl Iterator<Item = &terms::ActivatedAbility> {}

    #[must_use]
    pub fn ordered_activated_abilities(&self) -> Vec<terms::ActivatedAbility> {}

    pub fn continuous_abilities(&self) -> impl Iterator<Item = &terms::Continuous> {}

    pub fn replacement_abilities(&self) -> impl Iterator<Item = &terms::Replacement> {}

    pub fn keyword_continuous_abilities(&self) -> Vec<terms::Continuous> {}

    pub fn keywords(&self) -> impl Iterator<Item = logic::Keyword> + '_ {}

    /// 702.37a: every face-down ability printed on this card (morph today), in printed order.
    #[must_use]
    pub fn face_down_abilities(&self) -> Vec<terms::FaceDownAbility> {}

    /// 708.11: what is applied while this permanent is being turned face up under `cause`
    /// (702.37b megamorph's counter when its cost was paid; a printed “As [this permanent] is
    /// turned face up” replacement for any cause).
    #[must_use]
    pub fn turned_up_modifications(
        &self,
        cause: &terms::EventId,
    ) -> Vec<terms::TurnedUpModification> {
    }

    #[must_use]
    pub fn alternative_cast_cost_from(
        &self,
        zone: terms::ZoneName,
    ) -> Option<terms::AlternativeCost> {
    }

    /// Every alternative cost from `zone`, in printed order (118.9a).
    #[must_use]
    pub fn alternative_cast_costs_from(
        &self,
        zone: terms::ZoneName,
    ) -> Vec<terms::AlternativeCost> {
    }

    /// Every additional cost this card's keywords grant, in printed order (702.33a kicker).
    #[must_use]
    pub fn additional_cast_costs(&self) -> Vec<terms::AdditionalCost> {}

    #[must_use]
    pub fn has_mana_ability(&self) -> bool {}

    #[must_use]
    pub fn with_card(self, module: &'static str) -> Self {}

    #[must_use]
    pub fn enchant(&self) -> Option<logic::Filter> {}
}

#[rustfmt::skip]
impl CardDefinition {
    #[must_use]
    pub fn has_keyword(&self, keyword: &logic::Keyword) -> bool { self.keywords().any(|candidate| candidate == *keyword) }

    /// 702.37a: the face-down ability with this keyword id, if this card has one.
    #[must_use]
    pub fn face_down_ability(&self, id: terms::KeywordId) -> Option<terms::FaceDownAbility> { self.face_down_abilities().into_iter().find(|ability| ability.id == id) }


    #[must_use]
    pub fn at<E: logic::RoleSet, F, R>(self, trigger: impl Into<card_text::abilities::typed_trigger::TypedTrigger<E>>, effect: F) -> Self where E::Handle: Default, F: FnOnce(E::Handle) -> R, R: Into<logic::Effect> { self.whenever(trigger, effect) }

    #[must_use]
    pub fn when<E: logic::RoleSet, F, R>(self, trigger: impl Into<card_text::abilities::typed_trigger::TypedTrigger<E>>, effect: F) -> Self where E::Handle: Default, F: FnOnce(E::Handle) -> R, R: Into<logic::Effect> { self.whenever(trigger, effect) }

    #[must_use]
    pub fn whenever<E: logic::RoleSet, F, R>(self, trigger: impl Into<card_text::abilities::typed_trigger::TypedTrigger<E>>, effect: F) -> Self where E::Handle: Default, F: FnOnce(E::Handle) -> R, R: Into<logic::Effect> { self.triggered(card_text::whenever(trigger, effect)) }
}

impl CardDefinition {
    #[must_use]
    pub fn keyword(mut self, keyword: logic::Keyword) -> Self {
        self.text.push(logic::Ability::from(keyword));
        self
    }

    #[must_use]
    pub fn supertype(mut self, supertype: terms::Supertype) -> Self {
        self.type_line.supertypes.push(supertype);
        self
    }

    #[must_use]
    pub fn subtype(mut self, subtype: terms::SubtypeId) -> Self {
        self.type_line.subtypes.push(subtype);
        self
    }

    #[must_use]
    pub fn creature(mut self, power_toughness: terms::PowerToughness) -> Self {
        if !self.type_line.types.contains(&terms::CardType::Creature) {
            self.type_line.types.push(terms::CardType::Creature);
        }
        self.power_toughness = Some(power_toughness);
        self
    }

    /// 301.7a Each Vehicle has a printed power and toughness, but it has these
    /// characteristics only if it’s also a creature. See rule 208.3.
    ///
    /// Printed values without the creature type (unlike `creature(..)`, which adds
    /// both).
    #[must_use]
    pub const fn power_toughness(mut self, power_toughness: terms::PowerToughness) -> Self {
        self.power_toughness = Some(power_toughness);
        self
    }

    #[must_use]
    pub fn artifact(mut self) -> Self {
        if !self.type_line.types.contains(&terms::CardType::Artifact) {
            self.type_line.types.push(terms::CardType::Artifact);
        }
        self
    }

    #[must_use]
    pub fn with_enter_tapped(mut self) -> Self {
        self.text.push(logic::Ability::from(card_text::statics::enter_tapped()));
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::creature;
    use crate::events;

    #[test]
    fn test_usage() {
        let bears = cards::creature(
            "Grizzly Bears",
            logic::Cost {
                generic: 1,
                green: 1,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        assert_eq!(bears.type_line.types, vec![terms::CardType::Creature]);
        assert_eq!(bears.colors(), vec![terms::Color::Green]);
        let indestructible =
            logic::Keyword::from_plain(terms::KeywordId("test/indestructible"), Vec::new);
        let myr = cards::artifact_creature(
            "Darksteel Myr",
            logic::Cost {
                generic: 3,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
                power: 0,
                toughness: 1,
            },
        )
        .keyword(indestructible.clone());
        assert_eq!(myr.keywords().collect::<Vec<_>>(), vec![indestructible]);
        let spell = cards::instant("Murder", logic::Cost::default())
            .spell(card_text::destroy(card_text::target(1, creature())));
        assert_eq!(
            spell.spell_ability(),
            Some(&card_text::destroy(card_text::target(1, creature())))
        );
    }

    #[test]
    fn card_macro_lists_one_ability_per_line() {
        let vigilant = logic::Keyword::from_plain(terms::KeywordId("test/vigilance"), Vec::new);
        let definition = cards::creature(
            "Grizzly Bears",
            logic::Cost {
                generic: 1,
                green: 1,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .abilities([
            logic::Ability::from(vigilant.clone()),
            logic::Ability::from(card_text::all(creature()).gain(vigilant.clone())),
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
            terms::Modification::Characteristic(terms::Layered::GainKeyword(vigilant))
        );
    }

    #[test]
    fn card_macro_accepts_zero_abilities() {
        let definition = cards::creature(
            "Grizzly Bears",
            logic::Cost {
                generic: 1,
                green: 1,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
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
        let definition = cards::land("Gruul Guildgate", []).with_enter_tapped();
        assert_eq!(
            definition.text,
            [logic::Ability::from(card_text::statics::enter_tapped())]
        );
    }

    #[test]
    #[should_panic(expected = "write one RestrictionId by hand")]
    fn card_macro_rejects_two_cants_on_one_event() {
        let definition = cards::creature(
            "Test Double Cant",
            logic::Cost {
                generic: 2,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
                power: 1,
                toughness: 1,
            },
        )
        .abilities([
            logic::Ability::from(
                card_text::all(creature()).cant::<events::Draw>(events::Draw::PLAYER),
            ),
            logic::Ability::from(
                card_text::all(creature()).cant::<events::Draw>(events::Draw::PLAYER),
            ),
        ])
        .with_card("card_definition::tests");
        assert_eq!(definition.continuous_abilities().count(), 2);
    }
}
