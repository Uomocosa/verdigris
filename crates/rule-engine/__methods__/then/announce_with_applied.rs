use bevy::prelude::{Commands, MessageWriter};

use crate::May;
use crate::StateBasedActionsPerformed;
use crate::rules;
use crate::rules::traits::event::Event;

pub fn announce_with_applied<E: Event>(
    then: rules::Then,
    event: &E,
    answers: &rules::Rules,
    commands: &mut Commands,
    asks: &mut MessageWriter<May<E>>,
    state_based_actions_performed: &mut StateBasedActionsPerformed,
    applied: &[rules::ReplacementInstance],
) {
    match then {
        rules::Then::Events(then) => {
            for template in then {
                template.instantiate(event, answers).announce_with_applied(commands, applied);
            }
            **state_based_actions_performed = true;
        }
        rules::Then::May(then) => {
            asks.write(May {
                event: event.clone(),
                then,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Commands, MessageReader, MessageWriter, ResMut};

    use crate::May;
    use crate::StateBasedActionsPerformed;
    use crate::events;
    use crate::rules;
    use crate::rules::ReplacedAttempt;
    use crate::testing::*;

    use super::announce_with_applied;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let happened = events::Draw {
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        let applied = vec![rules::ReplacementInstance {
            source: bevy::prelude::Entity::PLACEHOLDER,
            change: rules::RuleChange {
                target: rules::Target::event::<events::Draw>(),
                change: rules::Change::Must,
            },
        }];
        let applied_for_announce = applied.clone();
        game.app
            .world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut asks: MessageWriter<May<events::Draw>>,
                      mut performed: ResMut<StateBasedActionsPerformed>,
                      answers: rules::Rules| {
                    announce_with_applied(
                        rules::Then::Events(vec![rules::EventTemplate::Draw {
                            who: events::Draw::PLAYER.into(),
                            amount: rules::Amount::Fixed(2),
                        }]),
                        &happened,
                        &answers,
                        &mut commands,
                        &mut asks,
                        &mut performed,
                        &applied_for_announce,
                    );
                },
            )
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut attempts: MessageReader<ReplacedAttempt<events::Draw>>| {
                    let seen: Vec<_> = attempts.read().collect();
                    assert_eq!(seen.len(), 1);
                    assert_eq!(seen[0].event.amount, 2);
                    assert_eq!(seen[0].applied, applied);
                },
            )
            .unwrap();
    }
}
