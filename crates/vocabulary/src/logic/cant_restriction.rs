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
    pub fn as_long_as(mut self, condition: impl Into<logic::Condition>) -> Self {
        self.condition = condition.into().substitute_this(self.subject);
        self
    }

    /// Forbid the event only also when the other role has the stated quality
    /// (702.11d: “[quality] spells your opponents control or abilities … from [quality]
    /// sources”): both conditions must hold, as `RestrictionFilter::Both` writes them.
    #[must_use]
    pub fn with(mut self, quality: impl Into<logic::Filter>) -> Self {
        let quality =
            logic::RestrictionFilter::Quality(quality.into()).condition(self.subject, self.other);
        self.condition = self.condition & quality;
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
    pub fn unless(mut self, condition: impl Into<logic::Condition>) -> Self {
        self.condition = !condition.into().substitute_this(self.subject);
        self
    }

    /// Forbid the event except due to `cause`: “can’t transform except due to its daybound
    /// ability” (702.145b) is `.except_due_to(DAYBOUND_CAUSE)`.
    #[must_use]
    pub fn except_due_to(mut self, cause: terms::EventId) -> Self {
        self.condition = !logic::Condition::CausedBy(cause).substitute_this(self.subject);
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
    use crate::OPPONENT;
    use crate::card_text;
    use crate::events;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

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

        let cause = terms::EventId("702.145c/daybound");
        let due_to = CantRestriction::<events::Transform>::from_roles(
            events::Transform::PERMANENT,
            events::Transform::CAUSE,
        )
        .except_due_to(cause);
        let unless_due_to = CantRestriction::<events::Transform>::from_roles(
            events::Transform::PERMANENT,
            events::Transform::CAUSE,
        )
        .unless(logic::Condition::CausedBy(cause));
        assert_eq!(due_to, unless_due_to);

        let controlled = CantRestriction::<events::BecomeTarget>::from_roles(
            events::BecomeTarget::TARGET,
            events::BecomeTarget::TARGETED_BY,
        )
        .by(card_text::controlled_by(OPPONENT))
        .with(card_text::black());
        let both = logic::RestrictionFilter::Both(
            Box::new(logic::RestrictionFilter::from(card_text::controlled_by(
                OPPONENT,
            ))),
            Box::new(logic::RestrictionFilter::Quality(card_text::black())),
        );
        assert_eq!(
            controlled.condition,
            both.condition(
                events::BecomeTarget::TARGET,
                events::BecomeTarget::TARGETED_BY
            )
        );
    }
}
