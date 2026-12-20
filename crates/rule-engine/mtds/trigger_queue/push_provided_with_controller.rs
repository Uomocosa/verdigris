use bevy::prelude::Entity;
use vocabulary::logic::EventWithSource;
use vocabulary::logic::event::Event;

use crate::abilities;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;

pub fn push_provided_with_controller<E: Event>(
    queue: &mut stack::TriggerQueue,
    event: &E,
    sources: impl IntoIterator<Item = Entity>,
    controller: Option<players::PlayerId>,
    answers: &rules::Rules,
) {
    for source in sources {
        let context = events::AbilityContext {
            spell_or_ability: source,
        };
        for ability in answers.characteristics(source, true).triggered_abilities {
            let abilities::TriggerEvent::Provided {
                subject,
                definition,
            } = &ability.event
            else {
                continue;
            };
            let looks_back = definition.named().is_some_and(|named| {
                [
                    vocabulary::DIE.named(),
                    vocabulary::LEAVE_THE_BATTLEFIELD.named(),
                ]
                .into_iter()
                .flatten()
                .any(|look_back| look_back == named)
            });
            let checked = EventWithSource {
                event: event.clone(),
                source,
            };
            for (_id, holder) in definition.events().into_iter().filter(|(id, _)| *id == E::ID) {
                let Some(candidate) = (match answers.resolve(holder, event) {
                    Some(rules::ArgValue::Entity(found)) => Some(found),
                    Some(rules::ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
                    Some(rules::ArgValue::Player(player)) => Some(*player),
                    _ => None,
                }) else {
                    continue;
                };
                let matched_subject = answers.eval_for_trigger(subject, &context, Some(candidate));
                let matched_event = answers.eval_for_trigger(definition, &checked, Some(candidate));
                bevy::log::trace!(
                    target: "verdigris::603.2",
                    source = ?source,
                    event = ?E::ID,
                    candidate = ?candidate,
                    matched_event,
                    matched_subject,
                    looks_back,
                    controller = ?controller,
                    "trigger check"
                );
                if matched_event && matched_subject {
                    queue.push_checked_with_event(
                        source, controller, ability, answers, event, looks_back,
                    );
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;
    use vocabulary::logic;

    use super::push_provided_with_controller;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([RIGHTEOUS_CAUSE, GRIZZLY_BEARS]), P2]);
        let [cause] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RIGHTEOUS_CAUSE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let mut queue = stack::TriggerQueue::default();
                let attack = events::Attack {
                    attacker: *bears,
                    player: p2.id,
                };
                push_provided_with_controller(
                    &mut queue,
                    &attack,
                    [*cause, *bears],
                    Some(p1.id),
                    &answers,
                );
                assert_eq!(queue.len(), 1);
                assert_eq!(queue[0].source, *cause);
                assert_eq!(queue[0].controller, Some(p1.id));
                assert_eq!(
                    queue[0].event_args.arg(events::Attack::ATTACKER),
                    Some(logic::ArgValue::Entity(*bears))
                );
            })
            .unwrap();
        Ok(())
    }
}
