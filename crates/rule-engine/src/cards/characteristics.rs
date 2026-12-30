use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{Component, EntityCommands};

use crate::abilities;
use crate::cards;
use crate::counters;
use crate::effects;
use crate::players;
use magic_vocabulary::logic;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Characteristics {
    pub on_battlefield: bool,
    pub name: cards::CardName,
    pub supertypes: Vec<cards::Supertype>,
    pub mana_value: u32,
    pub types: Vec<cards::CardType>,
    pub subtypes: cards::Subtypes,
    pub colors: Vec<cards::Color>,
    pub power_toughness: Option<cards::PowerToughness>,
    pub loyalty: Option<u32>,
    pub keywords: Vec<logic::Keyword>,
    pub triggered_abilities: Vec<abilities::TriggeredAbility>,
    pub activated_abilities: Vec<abilities::ActivatedAbility>,
    pub continuous_abilities: Vec<abilities::Continuous>,
    pub any_time_abilities: Vec<effects::AnyTime>,
    pub state_based_abilities: Vec<effects::StateBased>,
    pub turn_based_abilities: Vec<effects::TurnBased>,
    pub sector_choices: Vec<effects::SectorChoice>,
    pub bandings: Vec<effects::Banding>,
    pub replacement_abilities: Vec<abilities::Replacement>,
    pub spell_ability: Option<logic::Effect>,
    pub keywords_before_spell_ability: usize,
    pub controller: Option<players::PlayerId>,
}

#[atomic_delegates]
impl Characteristics {
    #[must_use]
    pub fn from_printed(definition: &cards::CardDefinition, on_battlefield: bool) -> Self {}
}

#[atomic_delegates]
impl Characteristics {
    #[must_use]
    pub fn with_face_down(self, face_down: Option<&cards::FaceDown>) -> Self {}

    #[must_use]
    pub fn with_effects(self, effects: &[effects::ContinuousEffect]) -> Self {}

    #[must_use]
    pub fn with_counters(self, held: Option<&counters::Counters>) -> Self {}

    #[must_use]
    pub fn with_keyword_abilities(self) -> Self {}

    #[must_use]
    pub fn with_ability(self, ability: &logic::Ability) -> Self {}

    pub fn write_markers(
        &self,
        entity: &mut EntityCommands,
        current: cards::CurrentMarkersItem<'_, '_, '_>,
    ) {
    }
}

#[atomic_delegates]
impl Characteristics {
    #[must_use]
    pub(crate) fn with_layered(self, modification: &effects::Layered) -> Self {}

    pub(crate) fn write_triggered_markers(
        &self,
        entity: &mut EntityCommands,
        current: cards::CurrentMarkersItem<'_, '_, '_>,
    ) {
    }
}

impl Characteristics {
    pub(crate) fn sync_marker<M>(
        entity: &mut EntityCommands,
        desired: bool,
        current: bool,
        marker: M,
    ) where
        M: Component,
    {
        if desired == current {
            return;
        }
        if desired {
            entity.insert(marker);
        } else {
            entity.remove::<M>();
        }
    }

    pub(crate) const fn with_default_controller(
        mut self,
        entered_under: Option<players::PlayerId>,
    ) -> Self {
        if self.controller.is_none() {
            self.controller = entered_under;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::cost;
    use crate::pt;

    use super::Characteristics;

    #[test]
    fn test_usage() {
        let bears = cards::creature("Grizzly Bears", cost![1, G], pt!(2, 2));
        let characteristics = Characteristics::from_printed(&bears, true);
        assert!(characteristics.on_battlefield);
        assert_eq!(*characteristics.name, "Grizzly Bears");
        assert_eq!(characteristics.supertypes, Vec::<cards::Supertype>::new());
        assert_eq!(characteristics.mana_value, 2);
        assert_eq!(characteristics.types, vec![cards::CardType::Creature]);
        assert_eq!(characteristics.subtypes, cards::Subtypes::EMPTY);
        assert_eq!(characteristics.colors, vec![cards::Color::Green]);
        assert_eq!(characteristics.power_toughness, Some(pt!(2, 2)));
        assert_eq!(
            characteristics.loyalty, None,
            "306.5: only planeswalkers have loyalty"
        );
        assert_eq!(characteristics.keywords, Vec::new());
        assert_eq!(characteristics.triggered_abilities, Vec::new());
        assert_eq!(characteristics.activated_abilities, Vec::new());
        assert_eq!(characteristics.continuous_abilities, Vec::new());
        assert_eq!(characteristics.replacement_abilities, Vec::new());
        assert_eq!(characteristics.sector_choices, Vec::new());
        assert_eq!(characteristics.bandings, Vec::new());
        assert_eq!(characteristics.spell_ability, None);
        assert_eq!(characteristics.controller, None);
    }
}
