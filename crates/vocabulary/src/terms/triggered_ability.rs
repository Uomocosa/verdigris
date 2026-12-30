use atomic_delegate_macros::atomic_delegates;

use crate::card_text;
use crate::logic;
use crate::terms;

/// 603.1.
///
/// Triggered abilities have a trigger condition and an effect. They are written as
/// “[When/Whenever/At] [trigger condition or event], [effect]. [Instructions (if any).]”
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct TriggeredAbility {
    pub event: terms::TriggerEvent,
    pub intervening_if: Option<logic::Condition>,
    pub effect: logic::Effect,
    /// 113.6b: the zone this ability states it functions in. `None` keeps the 113.6
    /// default: the battlefield, or the stack for a spell's own cast triggers.
    pub functions_in: Option<terms::ZoneName>,
    /// 607.1: the linked pair this ability belongs to. `with_keyword_abilities` numbers the pairs
    /// of an object's ability list; `None` for an ability that is in no pair.
    pub pair: Option<terms::LinkPair>,
    /// The keyword that wrote this ability, stamped by `stamp_paid_instance` when the keyword's
    /// abilities are expanded (`Keyword::abilities_with_instance`); `None` for an ability no
    /// keyword wrote. The resolving ability's keyword is written as the `cause` of the events it
    /// makes (608.2), which `by_ability(..)` reads.
    pub keyword: Option<terms::KeywordId>,
}

#[rustfmt::skip]
impl TriggeredAbility {
    /// 603.7: a delayed triggered ability for the rest of the game (702.50a); a `BeginningOfStep`
    /// one is not consumed when it first triggers (603.7b, the stated duration).
    #[must_use]
    pub fn for_the_rest_of_the_game(self) -> logic::Effect { logic::Effect::from(card_text::delayed(self)) }
}

#[atomic_delegates]
impl TriggeredAbility {
    /// 113.6b: this ability functions only from `zone` (702.59a graveyard, 702.94a hand).
    #[must_use]
    pub fn functions_in(self, zone: impl Into<terms::ZoneName>) -> Self {}

    /// 714.2a: the Roman numeral of this chapter ability, if this is one.
    #[must_use]
    pub fn chapter_number(&self) -> Option<u32> {}

    /// Stamps the instance of keyword `id` onto this ability's intervening-if and effect
    /// (702.157b), so its `cost_of(ID)` reads only that instance's payments.
    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {}
}
