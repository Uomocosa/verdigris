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
/// 616.1. If two or more replacement and/or prevention effects are attempting to modify the way an
/// event affects an object or player, the affected object’s controller (or its owner if it has no
/// controller) or the affected player chooses one to apply, following the steps listed below. If
/// two or more players have to make these choices at the same time, choices are made in APNAP order
/// (see rule 101.4).
///
/// # Implementation
///
/// With several applicable `Instead` effects, the first affected object or player chooses one;
/// the chosen `Then` reaches the performer through the same path as a single replacement. When
/// several players would choose at the same time, 101.4's APNAP order is not implemented: only
/// the first affected object or player is asked.
pub fn r614_1a_r616_1_replacement_effects<E: Event>(
    mut incoming: MessageReader<Attempt<E>>,
    mut proceeds: MessageWriter<Resolve<E>>,
    mut asks: MessageWriter<May<E>>,
    mut choices: MessageWriter<actions::Ask>,
    mut answers: MessageReader<actions::Answered>,
    mut commands: Commands,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    mut pending_choice: Local<Option<actions::Choice>>,
    mut pending_event: Local<Option<E>>,
    answers_rules: rules::Rules,
) {
    for answered in answers.read() {
        let actions::Choice::Replacement(choice) = &answered.choice else {
            continue;
        };
        let Some(asked) = pending_choice.as_ref() else {
            continue;
        };
        if *asked != answered.choice {
            continue;
        }
        let actions::Action::ChooseReplacement(index) = &answered.answer else {
            continue;
        };
        let Some(then) = choice.options.get(*index).cloned() else {
            continue;
        };
        let Some(event) = pending_event.take() else {
            continue;
        };
        then.announce(
            &event,
            &answers_rules,
            &mut commands,
            &mut asks,
            &mut state_based_actions_performed,
        );
        *pending_choice = None;
    }
    for attempt in incoming.read() {
        let event = &**attempt;
        if !answers_rules.legal(event) {
            continue;
        }
        let options = answers_rules.replacements(event);
        let then = match options.len() {
            0 => None,
            1 => options.into_iter().next(),
            _ => match answers_rules.affected_player(event) {
                Some(player) => {
                    let choice = actions::Choice::Replacement(actions::ReplacementChoice {
                        player,
                        options,
                    });
                    choices.write(actions::Ask(choice.clone()));
                    *pending_choice = Some(choice);
                    *pending_event = Some(event.clone());
                    continue;
                }
                None => options.into_iter().next(),
            },
        };
        match then {
            Some(then) => then.announce(
                event,
                &answers_rules,
                &mut commands,
                &mut asks,
                &mut state_based_actions_performed,
            ),
            None => {
                proceeds.write(Resolve(event.clone()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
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
}
