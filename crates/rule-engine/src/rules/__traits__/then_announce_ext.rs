use bevy::prelude::{Commands, MessageWriter};

use crate::rules::traits::event_template_instantiate_ext::EventTemplateInstantiateExt;
use crate::{May, StateBasedActionsPerformed, rules};
use vocabulary::logic::event::Event;

pub trait ThenAnnounceExt {
    fn announce<E: Event>(
        self,
        event: &E,
        answers: &rules::Rules,
        commands: &mut Commands,
        asks: &mut MessageWriter<May<E>>,
        state_based_actions_performed: &mut StateBasedActionsPerformed,
    );

    fn announce_with_applied<E: Event>(
        self,
        event: &E,
        answers: &rules::Rules,
        commands: &mut Commands,
        asks: &mut MessageWriter<May<E>>,
        state_based_actions_performed: &mut StateBasedActionsPerformed,
        applied: &[rules::ReplacementInstance],
    );
}

impl ThenAnnounceExt for rules::Then {
    fn announce<E: Event>(
        self,
        event: &E,
        answers: &rules::Rules,
        commands: &mut Commands,
        asks: &mut MessageWriter<May<E>>,
        state_based_actions_performed: &mut StateBasedActionsPerformed,
    ) {
        self.announce_with_applied(
            event,
            answers,
            commands,
            asks,
            state_based_actions_performed,
            &[],
        );
    }

    fn announce_with_applied<E: Event>(
        self,
        event: &E,
        answers: &rules::Rules,
        commands: &mut Commands,
        asks: &mut MessageWriter<May<E>>,
        state_based_actions_performed: &mut StateBasedActionsPerformed,
        applied: &[rules::ReplacementInstance],
    ) {
        match self {
            Self::Events(then) => {
                for template in then {
                    template.instantiate(event, answers).announce_with_applied(commands, applied);
                }
                **state_based_actions_performed = true;
            }
            Self::May(then) => {
                asks.write(May {
                    event: event.clone(),
                    then,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Commands, MessageReader, MessageWriter, Res, ResMut};

    use crate::Attempt;
    use crate::May;
    use crate::StateBasedActionsPerformed;
    use crate::events;
    use crate::rules;
    use crate::rules::traits::then_announce_ext::ThenAnnounceExt;
    use crate::testing::*;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let happened = events::DrawFromEmptyLibrary { player };
        let then = rules::Then::Events(vec![rules::EventTemplate::WinGame {
            who: events::DrawFromEmptyLibrary::PLAYER.into(),
        }]);
        game.app
            .world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut asks: MessageWriter<May<events::DrawFromEmptyLibrary>>,
                      mut performed: ResMut<StateBasedActionsPerformed>,
                      answers: rules::Rules| {
                    then.clone().announce(
                        &happened,
                        &answers,
                        &mut commands,
                        &mut asks,
                        &mut performed,
                    );
                },
            )
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut attempts: MessageReader<Attempt<events::WinGame>>,
                      performed: Res<StateBasedActionsPerformed>| {
                    assert!(attempts.read().any(|attempt| **attempt == events::WinGame { player }));
                    assert!(**performed);
                },
            )
            .unwrap();
    }

    #[test]
    fn announce_with_applied_carries_the_applied_changes() {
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
                    rules::Then::Events(vec![rules::EventTemplate::Draw {
                        who: events::Draw::PLAYER.into(),
                        amount: rules::Amount::Fixed(2),
                    }])
                    .announce_with_applied(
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
                move |mut attempts: MessageReader<rules::ReplacedAttempt<events::Draw>>| {
                    let seen: Vec<_> = attempts.read().collect();
                    assert_eq!(seen.len(), 2);
                    assert!(seen.iter().all(|attempt| attempt.event.amount == 1));
                    assert!(seen.iter().all(|attempt| attempt.applied == applied));
                },
            )
            .unwrap();
    }

    #[test]
    fn announce_writes_may_for_optional_hooks() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let happened = events::DrawFromEmptyLibrary { player };
        game.app
            .world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut asks: MessageWriter<May<events::DrawFromEmptyLibrary>>,
                      mut performed: ResMut<StateBasedActionsPerformed>,
                      answers: rules::Rules| {
                    rules::may(rules::EventTemplate::Mill {
                        who: rules::Hooked::<events::OpeningHandAction>::PLAYER.into(),
                        amount: rules::Amount::Fixed(1),
                    })
                    .announce(
                        &happened,
                        &answers,
                        &mut commands,
                        &mut asks,
                        &mut performed,
                    );
                },
            )
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut asks: MessageReader<May<events::DrawFromEmptyLibrary>>| {
                    assert!(asks.read().any(|ask| {
                        ask.event == events::DrawFromEmptyLibrary { player }
                            && ask.then
                                == rules::EventTemplate::Mill {
                                    who: rules::Hooked::<events::OpeningHandAction>::PLAYER.into(),
                                    amount: rules::Amount::Fixed(1),
                                }
                    }));
                },
            )
            .unwrap();
    }
}
