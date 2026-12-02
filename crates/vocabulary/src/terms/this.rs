use crate::card_text;
use crate::logic;
use crate::logic::dealt::Dealt;
use crate::terms;

/// The spell or ability whose text is being written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct This;

#[rustfmt::skip]
impl This {
    #[must_use]
    pub const fn dies(self) -> terms::TriggerEvent { terms::TriggerEvent::Dies }
    #[must_use]
    pub fn as_<E: logic::event::Event>(self, holder: terms::ArgId) -> logic::event_rule::EventRule {
        logic::event_rule::EventRule::new::<E>(holder)
    }
    #[must_use]
    pub const fn attacks(self) -> terms::TriggerEvent { terms::TriggerEvent::Attacks }
    #[must_use]
    pub const fn attacks_alone(self) -> terms::TriggerEvent {
        terms::TriggerEvent::AttacksAlone
    }
    #[must_use]
    pub const fn attacks_and_isnt_blocked(self) -> terms::TriggerEvent {
        terms::TriggerEvent::AttacksAndIsntBlocked
    }
    #[must_use]
    pub const fn blocks(self) -> terms::TriggerEvent { terms::TriggerEvent::Blocks }
    #[must_use]
    pub fn blocks_a_creature_with(
        self,
        keyword: impl Into<terms::KeywordId>,
    ) -> terms::TriggerEvent {
        terms::TriggerEvent::BlocksACreatureWith(logic::Filter::has_keyword(keyword.into()))
    }
    #[must_use]
    pub const fn becomes_blocked(self) -> terms::TriggerEvent {
        terms::TriggerEvent::BecomesBlocked
    }
    #[must_use]
    pub fn deals<D: Dealt>(self, dealt: D) -> D::Builder { dealt.build() }
    #[must_use]
    pub fn get(self, got: impl logic::Gets) -> logic::Effect { card_text::get(got).to(self) }
    #[must_use]
    pub fn gain(self, kw: logic::Keyword) -> logic::Effect { card_text::gain(kw).to(self) }
    #[must_use]
    pub const fn cant_be(self, restriction: logic::CantRestriction) -> logic::CantRestriction { self.cant(restriction) }
}

impl This {
    #[must_use]
    pub const fn cant(self, restriction: logic::CantRestriction) -> logic::CantRestriction {
        let _ = self;
        restriction
    }
}
