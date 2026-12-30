use bevy::prelude::Entity;
use magic_vocabulary::logic::EventWithSource;
use magic_vocabulary::logic::event::Event;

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
            if !answers.triggered_ability_functions_in_zone(&ability, source) {
                bevy::log::trace!(
                    target: "verdigris::603.2",
                    source = ?source,
                    event = ?E::ID,
                    functions_in = ?ability.functions_in,
                    "trigger check: ability does not function from its source's zone (113.6)"
                );
                continue;
            }
            let abilities::TriggerEvent::Provided {
                subject,
                definition,
            } = &ability.event
            else {
                continue;
            };
            let named = match definition {
                magic_vocabulary::logic::Condition::Defines(named) => Some(named.id),
                _ => None,
            };
            let looks_back = named.is_some_and(|id| {
                [
                    magic_vocabulary::DIE.id(),
                    magic_vocabulary::LEAVE_THE_BATTLEFIELD.id(),
                ]
                .into_iter()
                .flatten()
                .any(|look_back| look_back == id)
            });
            let definition_condition = definition.clone();
            let definition_events = magic_vocabulary::logic::Definition::<
                magic_vocabulary::logic::NoRoles,
            >::from(definition.clone())
            .events();
            let checked = EventWithSource {
                event: event.clone(),
                source,
                pair: ability.pair,
            };
            for (_id, holder) in definition_events.into_iter().filter(|(id, _)| *id == E::ID) {
                let Some(candidate) = (match answers.resolve(holder, event) {
                    Some(rules::ArgValue::Entity(found)) => Some(found),
                    Some(rules::ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
                    Some(rules::ArgValue::Player(player)) => Some(*player),
                    _ => None,
                }) else {
                    continue;
                };
                let matched_subject = answers.eval_for_trigger(subject, &context, Some(candidate));
                let matched_event =
                    answers.eval_for_trigger(&definition_condition, &checked, Some(candidate));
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
                    bevy::log::trace!(
                        target: "verdigris::607.1",
                        source = ?source,
                        pair = ?ability.pair,
                        "607.1: a matched trigger carries its ability's pair"
                    );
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
    use crate::HAND;
    use crate::events;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;
    use magic_vocabulary::logic;
    use magic_vocabulary::logic::event::Event;

    use super::push_provided_with_controller;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RIGHTEOUS_CAUSE, GRIZZLY_BEARS, JACES_ERASURE]).hand([JACES_ERASURE]),
            P2,
        ]);
        let [cause] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RIGHTEOUS_CAUSE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [jace_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACES_ERASURE)?;
        let [jace_hand] = game.player(p1).cards_in(HAND).exactly::<1>(JACES_ERASURE)?;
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
                let draw = events::Draw {
                    player: p1.id,
                    amount: 1,
                    cause: events::Draw::ID,
                    drawn: Vec::new(),
                };
                let mut hand_queue = stack::TriggerQueue::default();
                push_provided_with_controller(&mut hand_queue, &draw, [*jace_hand], None, &answers);
                assert_eq!(
                    hand_queue.len(),
                    0,
                    "113.6: a battlefield ability does not function from hand"
                );
                let mut battlefield_queue = stack::TriggerQueue::default();
                push_provided_with_controller(
                    &mut battlefield_queue,
                    &draw,
                    [*jace_battlefield],
                    None,
                    &answers,
                );
                assert_eq!(battlefield_queue.len(), 1);
                let mut abilities = answers.characteristics(*jace_hand, true).triggered_abilities;
                assert_eq!(abilities.len(), 1);
                let plain = abilities.remove(0);
                assert!(!answers.triggered_ability_functions_in_zone(&plain, *jace_hand));
                assert!(answers.triggered_ability_functions_in_zone(&plain, *jace_battlefield));
                let from_hand = plain.clone().functions_in(magic_vocabulary::terms::ZoneName::Hand);
                assert!(answers.triggered_ability_functions_in_zone(&from_hand, *jace_hand));
                assert!(
                    !answers.triggered_ability_functions_in_zone(&from_hand, *jace_battlefield)
                );
                let from_graveyard =
                    plain.functions_in(magic_vocabulary::terms::ZoneName::Graveyard);
                assert!(!answers.triggered_ability_functions_in_zone(&from_graveyard, *jace_hand));
                assert!(
                    !answers
                        .triggered_ability_functions_in_zone(&from_graveyard, *jace_battlefield)
                );
            })
            .unwrap();
        Ok(())
    }
}
