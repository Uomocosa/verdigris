use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{Entity, Resource};
use derive_more::Deref;
use magic_vocabulary::logic::event::Event;

use crate::abilities;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;

#[derive(Resource, Debug, Default, Deref)]
pub struct TriggerQueue(pub Vec<stack::PendingTrigger>);

#[rustfmt::skip]
impl TriggerQueue {
    #[must_use]
    pub fn is_empty(&self) -> bool { (**self).is_empty() }
}

impl TriggerQueue {
    pub fn push(&mut self, trigger: stack::PendingTrigger) {
        let Self(pending) = self;
        pending.push(trigger);
    }

    pub fn take_pending(&mut self) -> Vec<stack::PendingTrigger> {
        let Self(pending) = self;
        std::mem::take(pending)
    }

    pub(crate) fn push_checked_with_controller(
        &mut self,
        source: Entity,
        controller: Option<players::PlayerId>,
        ability: abilities::TriggeredAbility,
        answers: &rules::Rules,
        event_args: stack::TriggerEventArgs,
    ) {
        let triggers = {
            let context = events::AbilityContext {
                spell_or_ability: source,
            };
            ability
                .intervening_if
                .iter()
                .all(|condition| answers.eval_for_trigger(condition, &context, None))
        };
        bevy::log::trace!(
            target: "verdigris::603.2",
            source = ?source,
            has_intervening_if = ability.intervening_if.is_some(),
            triggered = triggers,
            "intervening-if check"
        );
        if triggers {
            self.push(stack::PendingTrigger {
                source,
                controller,
                ability,
                event_args,
                looks_back: false,
            });
        }
    }
}

#[atomic_delegates]
impl TriggerQueue {
    pub(crate) fn push_provided_with_controller<E: magic_vocabulary::logic::event::Event>(
        &mut self,
        event: &E,
        sources: impl IntoIterator<Item = Entity>,
        controller: Option<players::PlayerId>,
        answers: &rules::Rules,
    ) {
    }

    pub(crate) fn push_checked_with_event<E: Event + Clone>(
        &mut self,
        source: Entity,
        controller: Option<players::PlayerId>,
        ability: abilities::TriggeredAbility,
        answers: &rules::Rules,
        event: &E,
        looks_back: bool,
    ) {
    }
}

#[rustfmt::skip]
impl TriggerQueue {
    pub(crate) fn push_provided<E: magic_vocabulary::logic::event::Event>(
        &mut self,
        event: &E,
        sources: impl IntoIterator<Item = Entity>,
        answers: &rules::Rules,
    ) { self.push_provided_with_controller(event, sources, None, answers); }

    pub(crate) fn push_checked(
        &mut self,
        source: Entity,
        ability: abilities::TriggeredAbility,
        answers: &rules::Rules,
        event_args: stack::TriggerEventArgs,
    ) { self.push_checked_with_controller(source, None, ability, answers, event_args); }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::YOU;
    use crate::abilities;
    use crate::stack;
    use crate::{another, creature};

    use super::TriggerQueue;

    #[test]
    fn test_usage() {
        let trigger = stack::PendingTrigger {
            source: Entity::PLACEHOLDER,
            controller: None,
            ability: abilities::TriggeredAbility {
                pair: None,
                keyword: None,
                event: another(creature()).provided(magic_vocabulary::ENTER).into(),
                intervening_if: None,
                effect: YOU.gain_life(1),
                functions_in: None,
            },
            event_args: stack::TriggerEventArgs::EMPTY,
            looks_back: false,
        };
        let mut queue = TriggerQueue::default();
        assert!(queue.is_empty());
        queue.push(trigger.clone());
        assert!(!queue.is_empty());
        assert_eq!(queue.take_pending(), [trigger]);
        assert!(queue.is_empty());
    }
}
