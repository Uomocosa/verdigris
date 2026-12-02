use atomic_delegate_macros::atomic_delegates;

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
    #[must_use]
    pub const fn ignores(self, restriction: logic::RestrictionId) -> logic::IgnoresRestriction { logic::IgnoresRestriction { restriction } }
    #[must_use]
    pub const fn counts_as(self, definition: terms::DefinitionId) -> logic::CountsAsDefinition { logic::CountsAsDefinition { definition } }
    #[must_use]
    pub const fn whenever(self, hook: logic::DamageHook) -> logic::DamageHook { hook }
    #[must_use]
    pub const fn instead_of(self, result: terms::ResultId) -> logic::InsteadOf { logic::InsteadOf { result } }
    #[must_use]
    pub fn doesnt(self, verb: impl Into<logic::EventVerb>) -> logic::SkipEvent { logic::SkipEvent::of(verb.into()) }
}

impl This {
    #[must_use]
    pub const fn cant(self, restriction: logic::CantRestriction) -> logic::CantRestriction {
        let _ = self;
        restriction
    }
}

#[atomic_delegates]
impl This {
    /// Attacks alone (CR 506.5): the only creature declared as an attacker.
    #[must_use]
    pub fn attacks_alone(self) -> terms::Trigger {}

    #[must_use]
    pub fn joins(self, definition: terms::DefinitionId) -> terms::Modification {}
    #[must_use]
    pub const fn may(self, verb: &logic::CantRestriction) -> logic::MayPermission {}
}
