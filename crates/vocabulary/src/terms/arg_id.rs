use crate::card_text;
use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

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

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::ArgId;

    #[test]
    fn test_usage() {
        let id = ArgId("spell_or_ability");
        assert_eq!(id.controller(), terms::ArgRef::ControllerOf(id));
        assert_eq!(id.owner(), terms::ArgRef::OwnerOf(id));
        assert_eq!(
            id.has(terms::Keyword::from_plain(
                terms::KeywordId("702.9/flying"),
                |_| Vec::new(),
            )),
            card_text::has_keyword(terms::KeywordId("702.9/flying")).of(id)
        );
        assert_eq!(id.exile(), terms::EventTemplate::Exile { what: id.into() });
        assert_eq!(
            id.is(terms::Value(2).or_more()),
            logic::Condition::ArgAmount(id, logic::Comparison::OrMore(2)),
        );
    }
}
