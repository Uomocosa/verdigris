use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

/// Every object or player matching a filter.
#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct All(pub logic::Filter);

#[atomic_delegates]
impl All {
    #[must_use]
    pub fn gain(&self, keyword: logic::Keyword) -> terms::Continuous {}

    #[must_use]
    pub fn get_pt(&self, power: i32, toughness: i32) -> terms::Continuous {}

    #[must_use]
    pub fn lose(&self, keyword: logic::Keyword) -> terms::Continuous {}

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
    pub fn cant<E: logic::event::Event>(
        &self,
        subject: impl logic::CantSubject<E>,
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
        restriction: logic::RestrictionId,
        holder: impl Into<terms::ArgRef>,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn allow(
        &self,
        restriction: logic::RestrictionId,
        alternative: logic::Condition,
        holder: impl Into<terms::ArgRef>,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn restriction<E: logic::event::Event>(
        &self,
        holder: impl Into<terms::ArgRef>,
        requirement: logic::Condition,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn requirement<E: logic::event::Event>(&self) -> terms::Continuous {}

    #[must_use]
    pub fn skip<E: logic::event::Event>(&self) -> terms::Continuous {}

    #[must_use]
    pub fn perform<E: logic::event::Event>(&self) -> terms::Continuous {}

    #[must_use]
    pub fn enter_tapped(&self) -> terms::Continuous {}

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

    /// 601.2f. "Noncreature spells cost {1} more to cast."
    #[must_use]
    pub fn costs_more_to_cast(&self, mana: logic::Cost) -> terms::Continuous {}

    /// 601.2f, 118.7. "... costs {1} less to cast."
    #[must_use]
    pub fn costs_less_to_cast(&self, mana: logic::Cost) -> terms::Continuous {}

    /// 601.2f, 702.41a. "... costs {1} less to cast for each [text] you control."
    #[must_use]
    pub fn costs_less_to_cast_for_each(
        &self,
        mana: logic::Cost,
        each: impl Into<terms::Count>,
    ) -> terms::Continuous {
    }
}

#[rustfmt::skip]
impl All {
    /// "... are considered to [definition]": the definition also holds for every object the
    /// filter matches, on the definition's own events (`ATTACK_ALONE` -> `Attack`).
    #[must_use]
    pub fn counts_as(&self, definition: impl Into<logic::Definition>) -> terms::Continuous { terms::Continuous::new(self, definition.into().widened(logic::Condition::True)) }
}
