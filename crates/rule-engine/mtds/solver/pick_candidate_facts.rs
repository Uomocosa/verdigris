use frogmyr::Facts;
use frogmyr::Rel;
use frogmyr::Value;

use crate::actions;
use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::events;
use crate::rules;

pub fn pick_candidate_facts(answers: &rules::Rules, facts: &mut Facts, pick: &actions::PickChoice) {
    let fixed = match &pick.among {
        actions::Candidates::Fixed(set) => Some(set),
        actions::Candidates::Checked { candidates, .. } => Some(candidates),
        actions::Candidates::Matching { .. } => None,
    };
    if let Some(set) = fixed {
        for candidate in set {
            let _ = facts.add(
                Rel("pick_candidate"),
                vec![
                    Value::Sym(*pick.id),
                    Value::Entity(candidate.to_bits()),
                    Value::Entity(candidate.to_bits()),
                ],
            );
        }
        return;
    }
    let actions::Candidates::Matching { context, check, .. } = &pick.among else {
        return;
    };
    let mut listed: Vec<bevy::prelude::Entity> = answers.visible_entities(pick.player);
    listed.extend(answers.players_in_game(rules::Players::All, None).iter().map(|player| **player));
    listed.sort();
    listed.dedup();
    for source in [pick.source, Some(context.spell_or_ability)].into_iter().flatten() {
        datalog::Solver::entity_facts(answers, facts, source);
    }
    if *check == actions::CandidateCheck::BecomeTarget {
        let _ = facts.add(
            datalog::Solver::ON_STACK,
            vec![Value::Entity(context.spell_or_ability.to_bits())],
        );
    }
    if let actions::CandidateCheck::Search(search) = check {
        let extra = datalog::Solver::searched_zone_cards(answers, facts, search.zone, pick.player);
        listed.extend(extra);
        listed.sort();
        listed.dedup();
    }
    for candidate in &listed {
        #[rustfmt::skip]
        let source = if let actions::CandidateCheck::Discard { cause, .. } = check { answers.resolve(events::Discard::Y.arg, &events::Discard { cards: vec![*candidate], cause: *cause }).and_then(|value| value.player()).map_or(context.spell_or_ability, |owner| *owner) } else { context.spell_or_ability };
        let _ = facts.add(
            Rel("pick_candidate"),
            vec![
                Value::Sym(*pick.id),
                Value::Entity(candidate.to_bits()),
                Value::Entity(source.to_bits()),
            ],
        );
    }
    if *check != actions::CandidateCheck::BecomeTarget {
        return;
    }
    datalog::Solver::waive_untranslated_restrictions(
        answers,
        facts,
        context.spell_or_ability,
        &listed,
    );
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use bevy::ecs::system::RunSystemOnce;
    use frogmyr::Facts;
    use frogmyr::Rel;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::pick_candidate_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let pick = actions::PickChoice {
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
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let mut facts = Facts::default();
                pick_candidate_facts(&answers, &mut facts, &pick);
                assert!(
                    facts.contains(
                        &Rel("pick_candidate"),
                        &[
                            Value::Sym("may"),
                            Value::Entity(bears.to_bits()),
                            Value::Entity(bears.to_bits()),
                        ]
                    ),
                    "the source bears is listed as its own candidate"
                );
                for row in facts.matching(
                    &Rel("pick_candidate"),
                    &[
                        Term::Var("CH"),
                        Term::Var(datalog::Solver::X_VAR),
                        Term::Var("S"),
                    ],
                ) {
                    assert_eq!(row.first(), Some(&Value::Sym("may")));
                }
            })
            .unwrap();
        Ok(())
    }
}
