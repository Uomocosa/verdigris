use atomic_delegate_macros::atomic_delegates;

use crate::card_text;
use crate::logic;
use crate::terms;

/// A restriction that forbids one role of an event, before a condition or id is chosen.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CantRestriction {
    pub(crate) event: terms::EventId,
    pub(crate) subject: terms::ArgId,
    pub(crate) other: terms::ArgId,
    pub(crate) condition: logic::Condition,
}

/// A "can't" restriction whose other role is filtered by creature keywords.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CantCreatureRestriction {
    pub(crate) restriction: logic::CantRestriction,
    pub(crate) filter: card_text::CreatureFilter,
}

impl CantRestriction {
    /// Start a restriction on the subject and other role of an event.
    pub(crate) const fn from_roles<E: logic::Event>(
        subject: terms::ArgId,
        other: terms::ArgId,
    ) -> Self {
        Self {
            event: E::ID,
            subject,
            other,
            condition: card_text::always(),
        }
    }

    /// Forbid the event when the filter holds of the other role.
    #[must_use]
    pub fn by(mut self, filter: impl Into<logic::RestrictionFilter>) -> Self {
        self.condition = filter.into().condition(self.subject, self.other);
        self
    }

    /// Forbid the event unless the filter holds of the other role.
    #[must_use]
    pub fn except_by(mut self, filter: impl Into<logic::RestrictionFilter>) -> Self {
        self.condition = !filter.into().condition(self.subject, self.other);
        self
    }
}

#[atomic_delegates]
impl CantRestriction {
    /// Continue the restriction with a filter on the other role's keywords.
    #[must_use]
    pub const fn creatures(self) -> logic::CantCreatureRestriction {}
    #[must_use]
    pub fn per(self, id: logic::RestrictionId) -> terms::Modification {}
}

impl CantCreatureRestriction {
    /// Require the other role to have this keyword.
    #[must_use]
    pub fn with(mut self, keyword: impl Into<terms::KeywordId>) -> Self {
        self.filter = self.filter.with(keyword);
        self
    }

    /// Require the other role to be without this keyword.
    #[must_use]
    pub fn without(mut self, keyword: impl Into<terms::KeywordId>) -> Self {
        self.filter = self.filter.without(keyword);
        self
    }
}

#[rustfmt::skip]
impl CantCreatureRestriction {
    #[must_use]
    pub fn or_with(self, keyword: impl Into<terms::KeywordId>) -> Self { self.with(keyword) }
    #[must_use]
    pub fn per(self, id: logic::RestrictionId) -> terms::Modification { self.restriction.by(self.filter).per(id) }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::events;
    use crate::keywords;
    use crate::logic;

    use super::CantRestriction;

    #[test]
    fn test_usage() {
        let id = logic::RestrictionId::rule("test/cant-restriction");
        let built = CantRestriction::from_roles::<events::DeclareBlocker>(
            events::DeclareBlocker::ATTACKER,
            events::DeclareBlocker::BLOCKER,
        )
        .by(card_text::creatures().without(keywords::shadow().id))
        .per(id);
        let written =
            logic::EventRule::new::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER)
                .forbid(!events::DeclareBlocker::BLOCKER.has(keywords::shadow().id))
                .citing(id);
        assert_eq!(built, written);

        let restriction = CantRestriction::from_roles::<events::DeclareBlocker>(
            events::DeclareBlocker::ATTACKER,
            events::DeclareBlocker::BLOCKER,
        );
        let built = restriction.creatures().without(keywords::shadow().id).per(id);
        assert_eq!(built, written);
    }
}
