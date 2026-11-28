use bevy::prelude::{Commands, Local, MessageReader, MessageWriter, ResMut};

use crate::Attempt;
use crate::May;
use crate::Resolve;
use crate::StateBasedActionsPerformed;
use crate::actions;
use crate::rules;
use crate::rules::traits::event::Event;

/// 614.1a Effects that use the word “instead” are replacement effects. Most replacement effects use
/// the word “instead” to indicate what events will be replaced with other events.
///
/// 614.5. A replacement effect doesn’t invoke itself repeatedly; it gets only one opportunity to
/// affect an event or any modified events that may replace that event.
///
/// 616.1. If two or more replacement and/or prevention effects are attempting to modify the way an
/// event affects an object or player, the affected object’s controller (or its owner if it has no
/// controller) or the affected player chooses one to apply, following the steps listed below. If
/// two or more players have to make these choices at the same time, choices are made in APNAP order
/// (see rule 101.4).
///
/// # Notes
///
/// With several applicable `Instead` effects, the affected object’s controller or affected player
/// chooses one; the chosen `Then` reaches the performer through the same pipeline as a single
/// replacement. Not implemented: 616.1’s “choices are made in APNAP order (see rule 101.4)” when
/// several players choose at the same time — only the first affected object or player is asked.
/// 614.5’s “gets only one opportunity to affect an event or any modified events that may replace
/// that event” compares effect instances; `Then::May` still drops the set; and only `Draw`, `Mill`,
/// `Create`, `Counter`, `DealDamage`, `LoseLife` and `GainLife` carry it on `ReplacedAttempt`.
/// One `Local<PendingReplacement<E>>` per registration holds a single pending choice, so a second
/// simultaneous choice for the same event type overwrites the first.
pub fn r614_1a_r614_5_r616_1_replacement_effects<E: Event>(
    mut incoming: MessageReader<Attempt<E>>,
    mut replaced: MessageReader<rules::ReplacedAttempt<E>>,
    mut proceeds: MessageWriter<Resolve<E>>,
    mut asks: MessageWriter<May<E>>,
    mut choices: MessageWriter<actions::Ask>,
    mut answers: MessageReader<actions::Answered>,
    mut commands: Commands,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    mut pending: Local<rules::PendingReplacement<E>>,
    answers_rules: rules::Rules,
) {
    let pending = &mut *pending;
    for answered in answers.read() {
        let actions::Choice::Replacement(_) = &answered.choice else {
            continue;
        };
        let Some(asked) = pending.choice.as_ref() else {
            continue;
        };
        if *asked != answered.choice {
            continue;
        }
        let actions::Action::ChooseReplacement(index) = &answered.answer else {
            continue;
        };
        let Some((instance, then)) = pending.options.drain(..).nth(*index) else {
            continue;
        };
        let Some(event) = pending.event.take() else {
            continue;
        };
        let mut applied = pending.take_applied();
        applied.push(instance);
        then.announce_with_applied(
            &event,
            &answers_rules,
            &mut commands,
            &mut asks,
            &mut state_based_actions_performed,
            &applied,
        );
        pending.choice = None;
    }
    let attempts = incoming
        .read()
        .map(|attempt| ((**attempt).clone(), Vec::new()))
        .chain(replaced.read().map(|attempt| (attempt.event.clone(), attempt.applied.clone())));
    for (event, applied) in attempts {
        if !answers_rules.legal(&event) {
            continue;
        }
        let options: Vec<_> = answers_rules
            .replacements(&event)
            .into_iter()
            .filter(|(instance, _)| !applied.contains(instance))
            .collect();
        let chosen = match options.len() {
            0 => None,
            1 => options.into_iter().next(),
            _ => match answers_rules.affected_player(&event) {
                Some(player) => {
                    let choice = actions::Choice::Replacement(actions::ReplacementChoice {
                        player,
                        options: options.iter().map(|(_, then)| then.clone()).collect(),
                    });
                    choices.write(actions::Ask(choice.clone()));
                    pending.choice = Some(choice);
                    pending.event = Some(event.clone());
                    pending.options = options;
                    pending.applied = applied;
                    continue;
                }
                None => options.into_iter().next(),
            },
        };
        match chosen {
            Some((instance, then)) => {
                let mut applied = applied;
                applied.push(instance);
                then.announce_with_applied(
                    &event,
                    &answers_rules,
                    &mut commands,
                    &mut asks,
                    &mut state_based_actions_performed,
                    &applied,
                );
            }
            None => {
                proceeds.write(Resolve(event));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::LIBRARY;
    use crate::actions;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn opponent_cannot_win_while_platinum_angel_is_on_the_battlefield() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(1, turns::Step::Untap).players([
            P1.battlefield([FELIDAR_SOVEREIGN]).life(40),
            P2.battlefield([PLATINUM_ANGEL]),
        ]);
        game.play([p1.pass_priority(), p1.pass_priority(), p2.pass_priority()])?;
        assert!(!game.has_won(p1));
        assert!(!game.has_lost(p1));
        Ok(())
    }

    #[test]
    fn drawing_from_an_empty_library_with_laboratory_maniac_wins_the_game_instead() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION])
                .battlefield([LABORATORY_MANIAC])
                .empty_library()
                .mana_pool(mana![2, U]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
        assert!(game.has_won(p1));
        assert!(!game.has_lost(p1));
        Ok(())
    }

    #[test]
    fn platinum_angel_stops_the_laboratory_maniac_win_without_losing() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION])
                .battlefield([LABORATORY_MANIAC])
                .empty_library()
                .mana_pool(mana![2, U]),
            P2.battlefield([PLATINUM_ANGEL]),
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
        assert!(!game.has_won(p1));
        assert!(!game.has_lost(p1));
        Ok(())
    }

    #[test]
    fn competing_replacements_ask_the_affected_objects_controller() -> TestResult {
        use crate::{BATTLEFIELD, EXILE};
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_owned_by(&P2, [GRIZZLY_BEARS])
                .battlefield([LEYLINE_OF_THE_VOID])
                .hand([MURDER])
                .mana_pool(mana![1, B, B]),
            P2.battlefield([TEST_KALITAS]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;

        let Some(actions::Choice::Replacement(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose which replacement applies");
        };
        assert_eq!(choice.player, p1.id);
        assert_eq!(choice.options.len(), 2);

        game.play([p1.choose_replacement(0)])?;
        assert!(game.moved(bears).to(EXILE).of(p2));
        Ok(())
    }

    #[test]
    fn two_thought_reflections_draw_four_cards_from_one_draw_step_draw() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.battlefield([THOUGHT_REFLECTION, THOUGHT_REFLECTION]).library([
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                MURDER,
                FOREST,
            ]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        let hand_before = game.player(p1).cards_in(HAND).count();

        game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;

        let Some(actions::Choice::Replacement(_)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose which replacement applies");
        };
        game.play([p1.choose_replacement(0)])?;
        game.pass_priority_all();
        game.pass_priority_all();

        assert!(game.moved(bears).to(HAND).of(p1));
        assert_eq!(game.player(p1).cards_in(HAND).count(), hand_before + 4);
        Ok(())
    }
}
