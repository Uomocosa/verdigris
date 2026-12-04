use crate::events;
use crate::logic;
use crate::terms;
use std::marker::PhantomData;

/// The trigger of a triggered ability with the role set of its backing event attached.
///
/// A card that names an event argument in its effect builds this from the plain trigger the card
/// text produces; no role type reaches the finished ability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedTrigger<E: logic::RoleSet = logic::NoRoles> {
    pub trigger: terms::Trigger,
    roles: PhantomData<fn() -> E>,
}

impl<E: logic::RoleSet> TypedTrigger<E> {
    #[must_use]
    pub fn new(trigger: terms::Trigger) -> Self {
        Self {
            trigger,
            roles: PhantomData,
        }
    }
}

#[rustfmt::skip]
impl<E: logic::RoleSet> From<terms::TriggerEvent> for TypedTrigger<E> {
    fn from(event: terms::TriggerEvent) -> Self { Self::new(event.into()) }
}

impl Default for events::attack::AttackRoles {
    fn default() -> Self {
        Self
    }
}

// no test_usage necessary
