use bevy::prelude::{Commands, MessageWriter};

use crate::rules::traits::event_template_instantiate_ext::EventTemplateInstantiateExt;
use crate::{May, StateBasedActionsPerformed, rules};
use vocabulary::rules::traits::event::Event;

pub trait ThenAnnounceExt {
    fn announce<E: Event>(
        self,
        event: &E,
        answers: &rules::Rules,
        commands: &mut Commands,
        asks: &mut MessageWriter<May<E>>,
        state_based_actions_performed: &mut StateBasedActionsPerformed,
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
        match self {
            Self::Events(then) => {
                for template in then {
                    template.instantiate(event, answers).announce(commands);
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
