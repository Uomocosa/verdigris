use crate::actions;
use crate::datalog;
use crate::players;

pub fn rejection(
    choice: &actions::Choice,
    answers: &datalog::Answers,
    player: players::PlayerId,
    answer: &actions::Action,
) -> Option<actions::Rejected> {
    match choice {
        actions::Choice::Pick(choice) => {
            let picked = match answer {
                actions::Action::Choose(picked) => picked.as_slice(),
                _ => &[],
            };
            match choice.check(answers, picked) {
                Ok(()) => None,
                Err(why) => Some(actions::Rejected::InvalidChoice { player, why }),
            }
        }
        actions::Choice::Modes(choice) => {
            let picked = match answer {
                actions::Action::ChooseModes(picked) => picked.as_slice(),
                _ => &[],
            };
            match choice.check(picked) {
                Ok(()) => None,
                Err(why) => Some(actions::Rejected::InvalidChoice { player, why }),
            }
        }
        actions::Choice::Number(choice) => {
            let picked = match answer {
                actions::Action::ChooseNumber(picked) => *picked,
                _ => 0,
            };
            match choice.check(picked) {
                Ok(()) => None,
                Err(why) => Some(actions::Rejected::InvalidChoice { player, why }),
            }
        }
        actions::Choice::CombatDamage(_) => Some(actions::Rejected::InvalidCombatDamage { player }),
        actions::Choice::Replacement(choice) => match answer {
            actions::Action::ChooseReplacement(index) if choice.options.get(*index).is_some() => {
                None
            }
            _ => Some(actions::Rejected::InvalidReplacementChoice { player }),
        },
    }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use std::collections::BTreeSet;

    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::rules;
    use crate::testing::*;

    use super::rejection;

    #[test]
    fn test_usage() {
        let (mut game, [p1, ..]) = MockGame::new([P1, P2]);
        let first = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let choice = actions::Choice::Pick(actions::PickChoice {
            id: actions::ChoiceId("701.9b/discard"),
            player: p1.id,
            source: None,
            among: actions::Candidates::Fixed(BTreeSet::from([first])),
            count: actions::Count::exactly(1),
            ordered: false,
        });
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                assert_eq!(
                    rejection(
                        &choice,
                        &answers,
                        p1.id,
                        &actions::Action::Choose(vec![first])
                    ),
                    None
                );
                assert_eq!(
                    rejection(
                        &choice,
                        &answers,
                        p1.id,
                        &actions::Action::Choose(vec![first, first])
                    ),
                    Some(actions::Rejected::InvalidChoice {
                        player: p1.id,
                        why: actions::ChoiceWhy::Duplicate,
                    })
                );
            })
            .unwrap();
        assert!(game.player(p1).cards_in(HAND).has_no(GRIZZLY_BEARS));
    }

    #[test]
    fn an_out_of_range_replacement_answer_is_rejected() {
        let (mut game, [p1, ..]) = MockGame::new([P1, P2]);
        let choice = actions::Choice::Replacement(actions::ReplacementChoice {
            player: p1.id,
            options: vec![rules::ReplacementOutcome::Replaced(rules::Then::Effects(
                Vec::new(),
            ))],
        });
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                assert_eq!(
                    rejection(
                        &choice,
                        &answers,
                        p1.id,
                        &actions::Action::ChooseReplacement(0)
                    ),
                    None
                );
                assert_eq!(
                    rejection(
                        &choice,
                        &answers,
                        p1.id,
                        &actions::Action::ChooseReplacement(1)
                    ),
                    Some(actions::Rejected::InvalidReplacementChoice { player: p1.id })
                );
            })
            .unwrap();
    }
}
