use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::abilities;
use crate::effects;
use crate::keywords;
use crate::rules;
use crate::zones;

#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct All(pub effects::Filter);

#[atomic_delegates]
impl All {
    #[must_use]
    pub fn gain(&self, keyword: keywords::Keyword) -> abilities::Continuous {}

    #[must_use]
    pub fn get_pt(&self, power: i32, toughness: i32) -> abilities::Continuous {}

    #[must_use]
    pub fn instead(
        &self,
        event: rules::EventId,
        holder: impl Into<rules::ArgRef>,
        when: rules::Condition,
        then: impl Into<rules::Then>,
    ) -> abilities::Continuous {
    }

    #[must_use]
    pub fn lose(&self, keyword: keywords::Keyword) -> abilities::Continuous {}

    #[must_use]
    pub fn attack_as_though_it_had_haste(&self) -> abilities::Continuous {}

    #[must_use]
    pub fn cast_spells_as_though_they_had_flash(&self) -> abilities::Continuous {}

    #[must_use]
    pub fn must_attack(&self) -> abilities::Continuous {}

    #[must_use]
    pub fn must_block(&self) -> abilities::Continuous {}

    #[must_use]
    pub fn attack_without_tapping(&self) -> abilities::Continuous {}

    #[must_use]
    pub fn cant_lose_the_game(&self) -> abilities::Continuous {}

    #[must_use]
    pub fn cant<E: rules::traits::event::Event>(
        &self,
        holder: impl Into<rules::ArgRef>,
        id: rules::RestrictionId,
    ) -> abilities::Continuous {
    }

    #[must_use]
    pub fn cant_win_the_game(&self) -> abilities::Continuous {}

    #[must_use]
    pub fn dont_lose_unspent_mana(&self) -> abilities::Continuous {}

    #[must_use]
    pub fn tap_when_attacking(&self) -> abilities::Continuous {}

    #[must_use]
    pub fn as_though(
        &self,
        restriction: rules::RestrictionId,
        holder: impl Into<rules::ArgRef>,
    ) -> abilities::Continuous {
    }

    #[must_use]
    pub fn allow(
        &self,
        restriction: rules::RestrictionId,
        alternative: rules::Condition,
        holder: impl Into<rules::ArgRef>,
    ) -> abilities::Continuous {
    }

    #[must_use]
    pub fn restriction<E: rules::traits::event::Event>(
        &self,
        holder: impl Into<rules::ArgRef>,
        id: rules::RestrictionId,
        requirement: rules::Condition,
    ) -> abilities::Continuous {
    }

    #[must_use]
    pub fn requirement<E: rules::traits::event::Event>(&self) -> abilities::Continuous {}

    #[must_use]
    pub fn skip<E: rules::traits::event::Event>(&self) -> abilities::Continuous {}

    #[must_use]
    pub fn perform<E: rules::traits::event::Event>(&self) -> abilities::Continuous {}

    #[must_use]
    pub fn play_lands_from(&self, zone: zones::Zone) -> abilities::Continuous {}

    #[must_use]
    pub fn no_maximum_hand_size(&self) -> abilities::Continuous {}

    #[must_use]
    pub fn play_additional_lands(&self, count: u32) -> abilities::Continuous {}
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::effects;
    use crate::keywords;
    use crate::rules;
    use crate::statics;

    #[test]
    fn test_usage() {
        let filter = effects::Filter::card_type(cards::CardType::Creature);
        let keyword = keywords::Keyword::from_plain(keywords::KeywordId("test/stub"), Vec::new);
        let builder = statics::all(filter.clone());
        assert_eq!(*builder, filter);
        let ability = builder.gain(keyword.clone());
        assert_eq!(ability.filter, filter);
        assert_eq!(
            ability.modification,
            effects::Modification::Characteristic(effects::Layered::GainKeyword(keyword))
        );
        let conditional = statics::all(filter)
            .gain(keywords::Keyword::from_plain(
                keywords::KeywordId("test/other"),
                Vec::new,
            ))
            .as_long_as(rules::Condition::True);
        assert_eq!(conditional.as_long_as, Some(rules::Condition::True));
    }
}
