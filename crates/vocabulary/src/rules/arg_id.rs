use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Component;
use derive_more::Deref;

use crate::keywords;
use crate::rules;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct ArgId(pub &'static str);

#[rustfmt::skip]
impl ArgId {
    #[must_use]
    pub const fn controller(self) -> rules::ArgRef { rules::ArgRef::ControllerOf(self) }

    #[must_use]
    pub const fn owner(self) -> rules::ArgRef { rules::ArgRef::OwnerOf(self) }

    #[must_use]
    pub fn has(self, keyword: impl Into<keywords::KeywordId>) -> rules::Condition {
        rules::has_keyword(keyword.into()).of(self)
    }

    #[must_use]
    pub fn exile(self) -> rules::EventTemplate {
        rules::EventTemplate::Exile { what: self.into() }
    }

    #[must_use]
    pub fn is<C: Component>(self) -> rules::Condition {
        rules::has::<C>().of(self)
    }

    #[must_use]
    pub const fn is_amount(self, comparison: rules::Comparison) -> rules::Condition {
        rules::Condition::ArgAmount(self, comparison)
    }
}

#[atomic_delegates]
impl ArgId {
    #[must_use]
    pub fn lose_life(self, amount: impl Into<rules::Amount>) -> rules::EventTemplate {}
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::keywords;
    use crate::rules;

    use super::ArgId;

    #[test]
    fn test_usage() {
        let id = ArgId("spell_or_ability");
        assert_eq!(id.controller(), rules::ArgRef::ControllerOf(id));
        assert_eq!(id.owner(), rules::ArgRef::OwnerOf(id));
        assert_eq!(
            id.has(keywords::Keyword::from_plain(
                keywords::KeywordId("702.9/flying"),
                Vec::new,
            )),
            rules::has_keyword(keywords::KeywordId("702.9/flying")).of(id)
        );
        assert_eq!(id.exile(), rules::EventTemplate::Exile { what: id.into() });
        assert_eq!(
            id.is::<cards::Creature>(),
            rules::has::<cards::Creature>().of(id)
        );
        assert_eq!(
            id.has(keywords::KeywordId("702.9/flying")),
            rules::has_keyword(keywords::KeywordId("702.9/flying")).of(id)
        );
        assert_eq!(
            id.is_amount(rules::Value(2).or_more()),
            rules::Condition::ArgAmount(id, rules::Comparison::OrMore(2)),
        );
    }
}
