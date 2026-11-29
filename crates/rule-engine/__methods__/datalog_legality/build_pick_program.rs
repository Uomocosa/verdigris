use bevy::prelude::Entity;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

use crate::actions;
use crate::events;
use crate::legality;
use crate::rules;

pub fn build_pick_program(
    answers: &rules::Rules,
    pick: &actions::PickChoice,
) -> Result<frogmyr::Program, legality::TranslationError> {
    let actions::Candidates::Matching {
        filter,
        context,
        check,
    } = &pick.among
    else {
        return Ok(frogmyr::Program { rules: Vec::new() });
    };
    let triple = |name: &'static str| Atom {
        rel: Rel(name),
        terms: vec![Term::Var("CH"), Term::Var("C"), Term::Var("S")],
    };
    let mut rules = Vec::new();
    for body in legality::DatalogLegality::translate_pick_filter(answers, filter, *context)? {
        let mut match_body = vec![Literal::Pos(triple("pick_candidate"))];
        match_body.extend(body);
        rules.push(Rule {
            head: triple("pick_match"),
            body: match_body,
        });
    }
    let mut unmatched = triple("pick_candidate");
    unmatched.rel = legality::DatalogLegality::VIOLATES;
    unmatched.terms.push(Term::Val(Value::Sym("pick/not-matching")));
    rules.push(Rule {
        head: unmatched,
        body: vec![
            Literal::Pos(triple("pick_candidate")),
            Literal::Neg(triple("pick_match")),
        ],
    });
    if *check == actions::CandidateCheck::BecomeTarget {
        rules.extend(legality::Ruleset::base_rules::<events::BecomeTarget>());
        let card = rules::ArgRef::Arg(events::BecomeTarget::TARGET);
        let holder = rules::ArgRef::Arg(events::BecomeTarget::SPELL_OR_ABILITY);
        let candidate = legality::DatalogLegality::candidate_for::<events::BecomeTarget>().head;
        let players = answers.players_in_game(rules::Players::All, None);
        let mut listed: Vec<Entity> = answers.visible_entities(pick.player);
        listed.extend(players.iter().map(|player| **player));
        let mut written: Vec<rules::RestrictionId> = Vec::new();
        let mut next_hold = 0;
        for target in &listed {
            let event = events::BecomeTarget {
                target: *target,
                spell_or_ability: context.spell_or_ability,
            };
            let changes = legality::DatalogLegality::holder_changes(
                answers,
                &event,
                rules::Target::event::<events::BecomeTarget>(),
            );
            if changes.iter().all(|change| match change {
                rules::Change::Restrict { restriction, .. } => written.contains(&restriction.id),
                _ => true,
            }) {
                continue;
            }
            legality::DatalogLegality::card_restriction_rules(
                answers,
                &event,
                &candidate,
                &card,
                &holder,
                *events::BecomeTarget::ID,
                &mut rules,
                &mut next_hold,
            )?;
            for change in &changes {
                let rules::Change::Restrict { restriction, .. } = change else {
                    continue;
                };
                if written.contains(&restriction.id) {
                    continue;
                }
                if !rules.iter().any(|rule| {
                    *rule.head.rel == *legality::DatalogLegality::VIOLATES
                        && rule.head.terms.first()
                            == Some(&Term::Val(Value::Sym(*events::BecomeTarget::ID)))
                        && rule.head.terms.last() == Some(&Term::Val(Value::Sym(*restriction.id)))
                }) {
                    if legality::DatalogLegality::translatable_restriction(
                        &event,
                        restriction,
                        &card,
                        &holder,
                        &candidate,
                    ) {
                        return Err(legality::TranslationError::TooManyConditions(
                            legality::DatalogLegality::HOLDS_NAMES.len(),
                        ));
                    }
                    return Err(legality::TranslationError::Untranslatable(
                        restriction.condition.clone(),
                    ));
                }
                written.push(restriction.id);
            }
        }
    }
    Ok(frogmyr::Program { rules }.canonical())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::effects;
    use crate::events;
    use crate::legality;
    use crate::rules;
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
            let program = build_pick_program(answers, &matching).unwrap();
            assert_eq!(program.rules.len(), 2);
            assert!(program.rules.iter().any(|rule| *rule.head.rel == "pick_match"));
            assert!(
                program
                    .rules
                    .iter()
                    .any(|rule| *rule.head.rel == *legality::DatalogLegality::VIOLATES)
            );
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
            let program = build_pick_program(answers, &targeted).unwrap();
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
                filter: effects::Filter::controlled_by(rules::Players::Opponents),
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
                build_pick_program(answers, &fixed).unwrap().rules,
                Vec::new()
            );
            assert!(
                build_pick_program(answers, &matching).is_err(),
                "an untranslatable filter never answers silently"
            );
        })
        .unwrap();
        Ok(())
    }
}
