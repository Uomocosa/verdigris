use bevy::prelude::Entity;
use magic_vocabulary::logic::ArgValue;
use magic_vocabulary::logic::EventWithSource;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

use crate::abilities;
use crate::cards;
use crate::players;
use crate::rules;
use crate::stack;

pub fn push_checked_with_event<E: Event + Clone>(
    queue: &mut stack::TriggerQueue,
    source: Entity,
    controller: Option<players::PlayerId>,
    ability: abilities::TriggeredAbility,
    answers: &rules::Rules,
    event: &E,
    looks_back: bool,
) {
    let triggers = {
        let checked = EventWithSource {
            event: event.clone(),
            source,
            pair: None,
        };
        ability
            .intervening_if
            .iter()
            .all(|condition| answers.eval_for_trigger(condition, &checked, None))
    };
    bevy::log::trace!(
        target: "verdigris::603.2",
        source = ?source,
        event = ?E::ID,
        looks_back,
        has_intervening_if = ability.intervening_if.is_some(),
        triggered = triggers,
        "intervening-if check"
    );
    if triggers {
        let mut event_args = stack::TriggerEventArgs::from(event);
        if let Ok(found) = answers.entities.get(source)
            && let Some(linked) = found.get::<cards::LinkedObjects>()
        {
            let cards::LinkedObjects(by_designation) = linked;
            for (designation, objects) in by_designation {
                if !objects.is_empty() {
                    bevy::log::trace!(
                        target: "verdigris::607.2a",
                        source = ?source,
                        designation = ?designation,
                        objects = ?objects,
                        "capturing the source's linked objects for the trigger"
                    );
                    event_args.args.push((
                        terms::ArgId(**designation),
                        ArgValue::Entities(objects.clone()),
                    ));
                }
            }
        }
        queue.push(stack::PendingTrigger {
            source,
            controller,
            ability,
            event_args,
            looks_back,
        });
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::YOU;
    use crate::abilities;
    use crate::events;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;
    use crate::{another, creature};
    use magic_vocabulary::ENTER;

    use super::push_checked_with_event;

    #[test]
    fn test_usage() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1, P2]);
        let ability = abilities::TriggeredAbility {
            pair: None,
            keyword: None,
            event: another(creature()).provided(ENTER).into(),
            intervening_if: None,
            effect: YOU.gain_life(1),
            functions_in: None,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let ability = ability.clone();
                let event = events::MoveToZone {
                    exiled_by: None,
                    object: Entity::PLACEHOLDER,
                    from: Some(Entity::PLACEHOLDER),
                    to: Entity::PLACEHOLDER,
                    cause: rules::EventId("701.8a/destroy"),
                    counters: Vec::new(),
                    is_entering_tapped: false,
                    enters_face: None,
                    library_position: None,
                    then: None,
                };
                let mut queue = stack::TriggerQueue::default();
                push_checked_with_event(
                    &mut queue,
                    Entity::PLACEHOLDER,
                    None,
                    ability,
                    &answers,
                    &event,
                    true,
                );
                assert_eq!(queue.len(), 1);
                assert!(queue[0].looks_back);
            })
            .unwrap();
    }
}
