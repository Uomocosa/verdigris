use bevy::prelude::Entity;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;

use crate::actions;
use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::events;
use crate::rules;
use vocabulary::terms;

pub fn build_pick_program(
    answers: &rules::Rules,
    pick: &actions::PickChoice,
) -> Result<frogmyr::Program, datalog::TranslationError> {
    let actions::Candidates::Matching {
        filter,
        context,
        check,
    } = &pick.among
    else {
        return Ok(frogmyr::Program { rules: Vec::new() });
    };
    let mut rules = datalog::Ruleset::considered_rules();
    for body in datalog::Solver::translate_pick_condition(answers, filter, *context)? {
        let mut match_body = vec![Literal::Pos(datalog::Solver::triple("pick_candidate"))];
        match_body.extend(body);
        rules.push(Rule {
            head: datalog::Solver::triple("pick_match"),
            body: match_body,
        });
    }
    let mut unmatched = datalog::Solver::triple("pick_candidate");
    unmatched.rel = datalog::Solver::VIOLATES;
    unmatched.terms.push(Term::Val(Value::Sym("pick/not-matching")));
    rules.push(Rule {
        head: unmatched,
        body: vec![
            Literal::Pos(datalog::Solver::triple("pick_candidate")),
            Literal::Neg(datalog::Solver::triple("pick_match")),
        ],
    });
    let mut next_hold = 0;
    if *check == actions::CandidateCheck::BecomeTarget {
        rules.extend(datalog::Ruleset::base_rules::<events::BecomeTarget>());
        let (card, holder) = (events::BecomeTarget::X.arg, events::BecomeTarget::Y.arg);
        let players = answers.players_in_game(rules::Players::All, None);
        datalog::Solver::pick_check_rules(
            answers,
            pick,
            |target| events::BecomeTarget {
                target: if players.iter().any(|player| **player == target) {
                    terms::ObjectOrPlayer::Player(terms::PlayerId(target))
                } else {
                    terms::ObjectOrPlayer::Object(target)
                },
                targeted_by: context.spell_or_ability,
            },
            &card,
            &holder,
            &mut rules,
            &mut next_hold,
        )?;
    } else if let actions::CandidateCheck::Discard { cause, .. } = check {
        rules.extend(datalog::Ruleset::base_rules::<events::Discard>());
        let (card, holder) = (events::Discard::X.arg, events::Discard::Y.arg);
        datalog::Solver::pick_check_rules(
            answers,
            pick,
            |target| events::Discard {
                cards: vec![target],
                cause: *cause,
            },
            &card,
            &holder,
            &mut rules,
            &mut next_hold,
        )?;
    } else if let actions::CandidateCheck::Search(search) = check {
        rules.extend(datalog::Ruleset::base_rules::<events::Search>());
        let card = rules::ArgRef::Arg(events::Search::FOUND);
        let holder = rules::ArgRef::Arg(events::Search::CAUSE);
        let source = pick.source.unwrap_or(Entity::PLACEHOLDER);
        datalog::Solver::pick_check_rules(
            answers,
            pick,
            |target| search.synthetic(pick.player, source, vec![target]),
            &card,
            &holder,
            &mut rules,
            &mut next_hold,
        )?;
    } else if let actions::CandidateCheck::Sacrifice { cause } = check {
        rules.extend(datalog::Ruleset::base_rules::<events::Sacrifice>());
        let card = rules::ArgRef::Arg(events::Sacrifice::PERMANENT);
        let holder = rules::ArgRef::Arg(events::Sacrifice::CAUSE);
        datalog::Solver::pick_check_rules(
            answers,
            pick,
            |target| events::Sacrifice {
                permanent: target,
                cause: *cause,
                player: pick.player,
                source: pick.source.unwrap_or(Entity::PLACEHOLDER),
            },
            &card,
            &holder,
            &mut rules,
            &mut next_hold,
        )?;
    }
    Ok(frogmyr::Program { rules }.canonical())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::datalog;
    use crate::effects;
    use crate::events;
    use crate::testing::*;

    use super::build_pick_program;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let matching = actions::PickChoice {
            id: actions::ChoiceId("may"),
            player: p1.id,
            source: None,
            among: actions::Candidates::Matching {
                filter: effects::creature(),
                context: events::AbilityContext {
                    spell_or_ability: *bears,
                },
                check: actions::CandidateCheck::None,
            },
            count: actions::Count::up_to(2),
            ordered: false,
        };
        game.app.update();
        game.read_rules(|answers, _| {
            let program = build_pick_program(&answers.rules, &matching).unwrap();
            assert_eq!(
                program.rules.len(),
                8,
                "six considered fallback rules (601.3e) plus the pick match and its unmatched violation"
            );
            assert!(program.rules.iter().any(|rule| *rule.head.rel == "pick_match"));
            assert!(program.rules.iter().any(|rule| *rule.head.rel == *datalog::Solver::VIOLATES));
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn become_target_answers_add_the_become_target_rules() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let targeted = actions::PickChoice {
            id: actions::ChoiceId("may"),
            player: p1.id,
            source: None,
            among: actions::Candidates::Matching {
                filter: effects::creature(),
                context: events::AbilityContext {
                    spell_or_ability: *bears,
                },
                check: actions::CandidateCheck::BecomeTarget,
            },
            count: actions::Count::up_to(2),
            ordered: false,
        };
        game.app.update();
        game.read_rules(|answers, _| {
            let program = build_pick_program(&answers.rules, &targeted).unwrap();
            assert!(
                program.rules.iter().any(|rule| *rule.head.rel == "candidate"),
                "the BecomeTarget candidate rule covers players as well as objects"
            );
            assert!(
                program.rules.iter().any(|rule| *rule.head.rel == "pick_match"),
                "the filter still answers through pick_match"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn an_untranslatable_filter_is_an_explicit_error() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let fixed = actions::PickChoice {
            id: actions::ChoiceId("701.9b/discard"),
            player: p1.id,
            source: None,
            among: actions::Candidates::Fixed(BTreeSet::from([*bears])),
            count: actions::Count::exactly(1),
            ordered: false,
        };
        let matching = actions::PickChoice {
            id: actions::ChoiceId("may"),
            player: p1.id,
            source: None,
            among: actions::Candidates::Matching {
                filter: effects::token(),
                context: events::AbilityContext {
                    spell_or_ability: *bears,
                },
                check: actions::CandidateCheck::None,
            },
            count: actions::Count::up_to(2),
            ordered: false,
        };
        let enchanted = actions::PickChoice {
            id: actions::ChoiceId("may"),
            player: p1.id,
            source: None,
            among: actions::Candidates::Matching {
                filter: effects::Filter::from(vocabulary::logic::Condition::Enchanted),
                context: events::AbilityContext {
                    spell_or_ability: *bears,
                },
                check: actions::CandidateCheck::None,
            },
            count: actions::Count::up_to(2),
            ordered: false,
        };
        game.app.update();
        game.read_rules(|answers, _| {
            assert_eq!(
                build_pick_program(&answers.rules, &fixed).unwrap().rules,
                Vec::new()
            );
            let token_program = build_pick_program(&answers.rules, &matching).unwrap();
            assert!(
                token_program.rules.iter().any(|rule| *rule.head.rel == "pick_match"),
                "a token filter now answers through pick_match"
            );
            assert!(
                build_pick_program(&answers.rules, &enchanted).is_err(),
                "an untranslatable filter never answers silently"
            );
        })
        .unwrap();
        Ok(())
    }
}
