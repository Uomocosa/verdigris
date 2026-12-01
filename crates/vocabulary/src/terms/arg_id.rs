use crate::card_text;
use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

/// The name of one slot in an event's argument list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct ArgId(pub &'static str);

#[rustfmt::skip]
impl ArgId {
    #[must_use]
    pub const fn controller(self) -> terms::ArgRef { terms::ArgRef::ControllerOf(self) }

    #[must_use]
    pub const fn owner(self) -> terms::ArgRef { terms::ArgRef::OwnerOf(self) }

    #[must_use]
    pub fn has(self, keyword: impl Into<terms::KeywordId>) -> logic::Condition {
        card_text::has_keyword(keyword.into()).of(self)
    }

    #[must_use]
    pub fn exile(self) -> terms::EventTemplate {
        terms::EventTemplate::Exile { what: self.into() }
    }

    #[must_use]
    pub const fn is(self, comparison: logic::Comparison) -> logic::Condition {
        logic::Condition::ArgAmount(self, comparison)
    }
}

#[atomic_delegates]
impl ArgId {
    #[must_use]
    pub fn lose_life(self, amount: impl Into<terms::Amount>) -> terms::EventTemplate {}
}
