use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::effects;
use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct All(pub effects::Filter);

#[atomic_delegates]
impl All {
    #[must_use]
    pub fn gain(&self, keyword: terms::Keyword) -> terms::Continuous {}

    #[must_use]
    pub fn get_pt(&self, power: i32, toughness: i32) -> terms::Continuous {}

    #[must_use]
    pub fn lose(&self, keyword: terms::Keyword) -> terms::Continuous {}

    #[must_use]
    pub fn attack_as_though_it_had_haste(&self) -> terms::Continuous {}

    #[must_use]
    pub fn cast_spells_as_though_they_had_flash(&self) -> terms::Continuous {}

    #[must_use]
    pub fn must_attack(&self) -> terms::Continuous {}

    #[must_use]
    pub fn must_block(&self) -> terms::Continuous {}

    #[must_use]
    pub fn attack_without_tapping(&self) -> terms::Continuous {}

    #[must_use]
    pub fn cant_lose_the_game(&self) -> terms::Continuous {}

    #[must_use]
    pub fn cant<E: rules::traits::event::Event>(
        &self,
        holder: impl Into<rules::ArgRef>,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn cant_win_the_game(&self) -> terms::Continuous {}

    #[must_use]
    pub fn dont_lose_unspent_mana(&self) -> terms::Continuous {}

    #[must_use]
    pub fn tap_when_attacking(&self) -> terms::Continuous {}

    #[must_use]
    pub fn as_though(
        &self,
        restriction: rules::RestrictionId,
        holder: impl Into<rules::ArgRef>,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn allow(
        &self,
        restriction: rules::RestrictionId,
        alternative: rules::Condition,
        holder: impl Into<rules::ArgRef>,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn restriction<E: rules::traits::event::Event>(
        &self,
        holder: impl Into<rules::ArgRef>,
        requirement: rules::Condition,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn requirement<E: rules::traits::event::Event>(&self) -> terms::Continuous {}

    #[must_use]
    pub fn skip<E: rules::traits::event::Event>(&self) -> terms::Continuous {}

    #[must_use]
    pub fn perform<E: rules::traits::event::Event>(&self) -> terms::Continuous {}

    #[must_use]
    pub fn play_lands_from(&self, zone: terms::Zone) -> terms::Continuous {}

    #[must_use]
    pub fn no_maximum_hand_size(&self) -> terms::Continuous {}

    #[must_use]
    pub fn play_additional_lands(&self, count: u32) -> terms::Continuous {}

    #[must_use]
    pub fn can_block_an_additional_creature(&self) -> terms::Continuous {}

    #[must_use]
    pub fn limit_draws_per_turn(&self, count: u32) -> terms::Continuous {}
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::cards;
    use crate::effects;
    use crate::rules;
    use crate::terms;

    #[test]
    fn test_usage() {
        let filter = effects::Filter::card_type(cards::CardType::Creature);
        let keyword = terms::Keyword::from_plain(terms::KeywordId("test/stub"), |_| Vec::new());
        let builder = card_text::all(filter.clone());
        assert_eq!(*builder, filter);
        let ability = builder.gain(keyword.clone());
        assert_eq!(ability.filter, filter);
        assert_eq!(
            ability.modification,
            effects::Modification::Characteristic(effects::Layered::GainKeyword(keyword))
        );
        let conditional = card_text::all(filter)
            .gain(terms::Keyword::from_plain(
                terms::KeywordId("test/other"),
                |_| Vec::new(),
            ))
            .as_long_as(rules::Condition::True);
        assert_eq!(conditional.as_long_as, Some(rules::Condition::True));
    }
}
