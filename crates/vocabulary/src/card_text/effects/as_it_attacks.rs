use crate::card_text::abilities::typed_trigger::TypedTrigger;
use crate::logic;
use crate::terms;

#[must_use]
pub fn as_<E>(
    trigger: impl Into<TypedTrigger<E>>,
    effect: impl Into<logic::Effect>,
) -> terms::Replacement
where
    E: logic::RoleSet + logic::event::Event,
{
    let trigger: TypedTrigger<E> = trigger.into();
    let definition = match trigger.trigger.event {
        terms::TriggerEvent::Provided { definition, .. } => definition,
        _ => logic::Definition::from(!logic::Condition::True),
    };
    terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<E>(),
        change: terms::Change::Hook {
            holder: E::HOLDER,
            when: logic::Condition::from(definition).of(E::HOLDER),
            then: terms::Then::Effects(vec![effect.into()]),
            cause: terms::EventId(""),
        },
    }))
}
