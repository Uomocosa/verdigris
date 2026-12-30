use crate::card_text;
use crate::logic;
use crate::terms;

/// A trigger whose subject is `THIS` (`THIS.provided(..)`).
///
/// Only this form may take a damage hook's `also(..)` (120.3f): a hook built from
/// any other subject's `provided(..)` would silently read as `THIS`, so
/// `TypedTrigger` itself offers no `also(..)`. In every other place this is the
/// `TypedTrigger` it wraps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThisProvided<E: logic::RoleSet = logic::NoRoles>(
    pub card_text::abilities::typed_trigger::TypedTrigger<E>,
);

impl<E: logic::RoleSet> ThisProvided<E> {
    /// 603.4: an intervening `if` is checked both when the ability triggers and as it resolves.
    #[must_use]
    pub fn if_(self, condition: impl Into<logic::Condition>) -> Self {
        let Self(mut trigger) = self;
        trigger.trigger.intervening_if = Some(condition.into());
        Self(trigger)
    }

    pub(crate) fn into_trigger(self) -> card_text::abilities::typed_trigger::TypedTrigger<E> {
        let Self(trigger) = self;
        trigger
    }
}

impl<E: logic::RoleSet> ThisProvided<E>
where
    E::Handle: Default,
{
    /// 603.4: an intervening `if` may name a role of the triggering event.
    #[must_use]
    pub fn if_with(self, condition: impl FnOnce(E::Handle) -> logic::Condition) -> Self {
        let Self(mut trigger) = self;
        trigger.trigger.intervening_if = Some(condition(E::Handle::default()));
        Self(trigger)
    }
}

#[rustfmt::skip]
impl<E: logic::RoleSet> From<card_text::abilities::typed_trigger::TypedTrigger<E>> for ThisProvided<E> {
    fn from(trigger: card_text::abilities::typed_trigger::TypedTrigger<E>) -> Self { Self(trigger) }
}

#[rustfmt::skip]
impl<E: logic::RoleSet> From<ThisProvided<E>> for card_text::abilities::typed_trigger::TypedTrigger<E> {
    fn from(provided: ThisProvided<E>) -> Self { provided.into_trigger() }
}

#[rustfmt::skip]
impl<E: logic::RoleSet> From<ThisProvided<E>> for terms::TriggerEvent {
    fn from(provided: ThisProvided<E>) -> Self { Self::from(provided.into_trigger()) }
}

#[rustfmt::skip]
impl<E: logic::RoleSet> From<ThisProvided<E>> for logic::EventPattern {
    fn from(provided: ThisProvided<E>) -> Self { Self::from(provided.into_trigger()) }
}

#[cfg(test)]
mod tests {
    use crate::ATTACK;
    use crate::THIS;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::ThisProvided;

    #[test]
    fn test_usage() {
        let provided: ThisProvided<_> = THIS.provided(ATTACK);
        assert_eq!(
            terms::TriggerEvent::from(provided.clone()),
            terms::TriggerEvent::from(logic::Filter::from(THIS).provided(ATTACK))
        );
        let conditional = provided.if_(logic::Condition::True);
        assert_eq!(
            card_text::abilities::typed_trigger::TypedTrigger::from(conditional)
                .trigger
                .intervening_if,
            Some(logic::Condition::True)
        );
        let _ = card_text::whenever(THIS.provided(ATTACK), |_| card_text::draw(1));
    }
}
