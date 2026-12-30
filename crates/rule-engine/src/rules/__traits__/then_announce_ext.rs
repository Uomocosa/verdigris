use bevy::prelude::{Commands, MessageWriter};

use crate::{May, StateBasedActionsPerformed, rules};
use magic_vocabulary::logic::event::Event;

pub trait ThenAnnounceExt {
    fn announce<E: Event>(
        self,
        event: &E,
        answers: &rules::Rules,
        commands: &mut Commands,
        asks: &mut MessageWriter<May<E>>,
        state_based_actions_performed: &mut StateBasedActionsPerformed,
    ) where
        Self: Sized,
    {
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
    ) where
        Self: Sized,
    {
        self.announce_core(
            event,
            None,
            answers,
            commands,
            asks,
            state_based_actions_performed,
            applied,
        );
    }

    fn announce_with_cause<E: Event>(
        self,
        event: &E,
        cause: Option<rules::EventId>,
        answers: &rules::Rules,
        commands: &mut Commands,
        asks: &mut MessageWriter<May<E>>,
        state_based_actions_performed: &mut StateBasedActionsPerformed,
    ) where
        Self: Sized,
    {
        self.announce_core(
            event,
            cause,
            answers,
            commands,
            asks,
            state_based_actions_performed,
            &[],
        );
    }

    fn announce_core<E: Event>(
        self,
        event: &E,
        cause: Option<rules::EventId>,
        answers: &rules::Rules,
        commands: &mut Commands,
        asks: &mut MessageWriter<May<E>>,
        state_based_actions_performed: &mut StateBasedActionsPerformed,
        applied: &[rules::ReplacementInstance],
    );
}

impl ThenAnnounceExt for rules::Then {
    fn announce_core<E: Event>(
        self,
        event: &E,
        cause: Option<rules::EventId>,
        answers: &rules::Rules,
        commands: &mut Commands,
        asks: &mut MessageWriter<May<E>>,
        state_based_actions_performed: &mut StateBasedActionsPerformed,
        applied: &[rules::ReplacementInstance],
    ) {
        match self {
            Self::Effects(effects) => {
                let mut context = rules::EffectContext::for_event(event, answers, applied, &[]);
                if let Some(cause) = cause {
                    context.cause = cause;
                }
                for effect in effects {
                    if let Some(may) = &effect.may {
                        let chooser = context
                            .resolve_subject(may)
                            .first()
                            .copied()
                            .unwrap_or(context.controller);
                        asks.write(May {
                            event: event.clone(),
                            then: Self::Effects(vec![effect]),
                            chooser,
                            applied: applied.to_vec(),
                        });
                    } else {
                        rules::EffectPerformer
                            .perform_and_write(&effect, &context, commands, applied);
                    }
                }
                **state_based_actions_performed = true;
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
    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::rules::traits::then_announce_ext::ThenAnnounceExt;
    use crate::testing::*;
    use magic_vocabulary::logic;
    use magic_vocabulary::terms::arg_ref::HOOKED_PLAYER;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let happened = events::DrawFromEmptyLibrary { player };
        let then = rules::Then::Effects(vec![
            effects::win_the_game().affected_by(events::DrawFromEmptyLibrary::PLAYER),
        ]);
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
            drawn: Vec::new(),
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
            pair: None,
        }];
        let applied_for_announce = applied.clone();
        game.app
            .world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut asks: MessageWriter<May<events::Draw>>,
                      mut performed: ResMut<StateBasedActionsPerformed>,
                      answers: rules::Rules| {
                    rules::Then::Effects(vec![effects::draw(2).affected_by(events::Draw::PLAYER)])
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
                    assert_eq!(seen.len(), 1);
                    assert!(seen.iter().all(|attempt| attempt.event.amount == 2));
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
        let expected = rules::Then::Effects(vec![logic::Effect {
            may: Some(HOOKED_PLAYER.into()),
            ..effects::mill(1).affected_by(HOOKED_PLAYER)
        }]);
        game.app
            .world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut asks: MessageWriter<May<events::DrawFromEmptyLibrary>>,
                      mut performed: ResMut<StateBasedActionsPerformed>,
                      answers: rules::Rules| {
                    rules::may(effects::mill(1).affected_by(HOOKED_PLAYER)).announce(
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
                            && ask.then == expected
                            && ask.chooser == player
                            && ask.applied.is_empty()
                    }));
                },
            )
            .unwrap();
    }
}
