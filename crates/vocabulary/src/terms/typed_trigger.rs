use crate::logic;
use crate::terms;
use std::marker::PhantomData;

/// The trigger of a triggered ability with the role set of its backing event attached.
///
/// A card names an event argument in its effect by taking a closure over this trigger's handle;
/// the closure runs once when the card is built and only plain data reaches the finished ability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedTrigger<E: logic::RoleSet = logic::NoRoles> {
    pub trigger: terms::Trigger,
    roles: PhantomData<fn() -> E>,
}

impl<E: logic::RoleSet> TypedTrigger<E> {
    /// Wrap a plain trigger, attaching the role set of the definition that backs it.
    #[must_use]
    pub fn new(trigger: impl Into<terms::Trigger>) -> Self {
        Self {
            trigger: trigger.into(),
            roles: PhantomData,
        }
    }

    /// 603.4: an intervening `if` is checked both when the ability triggers and as it resolves.
    #[must_use]
    pub fn if_(mut self, condition: logic::Condition) -> Self {
        self.trigger.intervening_if = Some(condition);
        self
    }
}

impl<E: logic::RoleSet> TypedTrigger<E>
where
    E::Handle: Default,
{
    /// 603.4: an intervening `if` may name a role of the triggering event.
    #[must_use]
    pub fn if_with(mut self, condition: impl FnOnce(E::Handle) -> logic::Condition) -> Self {
        self.trigger.intervening_if = Some(condition(E::Handle::default()));
        self
    }
}

impl TypedTrigger<logic::NoRoles> {
    /// The beginning of the next cleanup step, a moment that has no event roles.
    #[must_use]
    pub fn beginning_of_next_cleanup() -> Self {
        Self::new(terms::TriggerEvent::beginning_of_next_cleanup())
    }

    /// 603.7b: "the next time its trigger event occurs" for a step-beginning event.
    #[must_use]
    pub fn the_next(step: logic::Step) -> Self {
        Self::new(terms::TriggerEvent::BeginningOfNext(step))
    }
}

#[rustfmt::skip]
impl From<terms::TriggerEvent> for TypedTrigger<logic::NoRoles> {
    fn from(event: terms::TriggerEvent) -> Self { Self::new(event) }
}

#[rustfmt::skip]
impl From<terms::Trigger> for TypedTrigger<logic::NoRoles> {
    fn from(trigger: terms::Trigger) -> Self { Self::new(trigger) }
}

#[rustfmt::skip]
impl<E: logic::RoleSet> From<TypedTrigger<E>> for terms::TriggerEvent {
    fn from(typed: TypedTrigger<E>) -> Self { typed.trigger.event }
}

#[rustfmt::skip]
impl<E: logic::RoleSet> From<TypedTrigger<E>> for terms::Trigger {
    fn from(typed: TypedTrigger<E>) -> Self { typed.trigger }
}

// no test_usage necessary
