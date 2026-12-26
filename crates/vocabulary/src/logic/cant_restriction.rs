use std::marker::PhantomData;

use atomic_delegate_macros::atomic_delegates;

use crate::card_text;
use crate::logic;
use crate::terms;

/// A restriction that forbids one role of an event, before a condition or id is chosen.
///
/// The event is a type parameter (held only as a phantom, the id above is its value) so a
/// builder that needs the event type, `all(..).cant(..)`, can infer it from the restriction
/// instead of naming it: `all(PLAYER).cant(cast_spells())`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CantRestriction<E: logic::Event> {
    pub(crate) event: terms::EventId,
    pub(crate) subject: terms::ArgId,
    pub(crate) other: terms::ArgId,
    pub(crate) condition: logic::Condition,
    pub(crate) citation: logic::RestrictionId,
    pub(crate) event_type: PhantomData<fn() -> E>,
}

impl<E: logic::Event> CantRestriction<E> {
    /// Start a restriction on the subject and other role of an event.
    pub(crate) const fn from_roles(subject: terms::ArgId, other: terms::ArgId) -> Self {
        Self {
            event: E::ID,
            subject,
            other,
            condition: card_text::always(),
            citation: logic::RestrictionId {
                card: logic::RestrictionId::UNSET,
                kind: logic::RestrictionId::UNSET,
                event: E::ID,
            },
            event_type: PhantomData,
        }
    }

    /// Name the CR restriction this verb waives, for permissions that read it from the verb.
    #[must_use]
    pub const fn citing(mut self, id: logic::RestrictionId) -> Self {
        self.citation = id;
        self
    }

    /// Forbid the event when the filter holds of the other role.
    #[must_use]
    pub fn by(mut self, filter: impl Into<logic::RestrictionFilter>) -> Self {
        self.condition = filter.into().condition(self.subject, self.other);
        self
    }

    /// Forbid the event while the condition holds (`THIS` is the restricted object).
    #[must_use]
    pub fn as_long_as(mut self, condition: &logic::Condition) -> Self {
        self.condition = condition.substitute_this(self.subject);
        self
    }

    /// Forbid the event unless the filter holds of the other role.
    #[must_use]
    pub fn except_by(mut self, filter: impl Into<logic::RestrictionFilter>) -> Self {
        self.condition = !filter.into().condition(self.subject, self.other);
        self
    }

    /// Forbid the event unless the condition holds (`THIS` is the restricted object).
    #[must_use]
    pub fn unless(mut self, condition: &logic::Condition) -> Self {
        self.condition = !condition.substitute_this(self.subject);
        self
    }
}

#[atomic_delegates]
impl<E: logic::Event> CantRestriction<E> {
    #[must_use]
    pub fn per(self, id: logic::RestrictionId) -> terms::Modification {}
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
        let built = CantRestriction::<events::DeclareBlocker>::from_roles(
            events::DeclareBlocker::ATTACKER,
            events::DeclareBlocker::BLOCKER,
        )
        .by(card_text::creature() & !card_text::with(keywords::shadow()))
        .per(id);
        let written =
            logic::EventRule::new::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER)
                .forbid(
                    (card_text::creature() & !card_text::with(keywords::shadow()))
                        .of(events::DeclareBlocker::BLOCKER),
                )
                .citing(id);
        assert_eq!(built, written);
    }
}
