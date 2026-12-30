use bevy::prelude::Entity;
use frogmyr::Value;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

use crate::actions;
use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;

pub fn push_cast_actions(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
    facts: &frogmyr::Facts,
    candidates: &[Entity],
    legal: &mut actions::LegalActions,
    modifications: &rules::ModificationsCache<'_, '_, '_>,
) {
    let Some(first) = candidates.first().copied() else {
        return;
    };
    let program = datalog::Solver::build_program(
        answers,
        &events::Cast {
            spell: first,
            caster: viewer,
        },
    );
    let forms_by_card: Vec<(Entity, Vec<terms::CastForm>)> = candidates
        .iter()
        .map(|card| (*card, datalog::Solver::forms_for(&answers.rules, *card)))
        .collect();
    let mut distinct_forms: Vec<terms::CastForm> = Vec::new();
    for (_, forms) in &forms_by_card {
        for form in forms {
            if !distinct_forms.contains(form) {
                distinct_forms.push(*form);
            }
        }
    }
    for form in distinct_forms {
        let mut form_facts = facts.clone();
        for (card, forms) in &forms_by_card {
            if forms.contains(&form) {
                datalog::Solver::form_facts(&answers.rules, &mut form_facts, *card, viewer, form);
            }
        }
        let derived = program.as_ref().ok().and_then(|program| program.evaluate(&form_facts).ok());
        for (card, forms) in &forms_by_card {
            if !forms.contains(&form) {
                continue;
            }
            let event = events::Cast {
                spell: *card,
                caster: viewer,
            };
            let verdict = derived.clone().map_or_else(
                || rules::Legality::Illegal(vec![rules::Why::NotPerformable]),
                |derived| {
                    let (ids, performs) = datalog::Solver::candidate_restriction_ids(
                        &answers.rules,
                        modifications,
                        &event,
                    );
                    datalog::Solver::candidate_legality(
                        &derived,
                        *events::Cast::ID,
                        Value::Entity(card.to_bits()),
                        Value::Entity(viewer.to_bits()),
                        ids,
                        performs,
                    )
                },
            );
            let mut failures = datalog::TranslationFailures::default();
            let verdict = datalog::Solver::recheck_cast_verdict(
                answers,
                *card,
                viewer,
                form,
                verdict,
                &mut failures,
            );
            legal.actions.push((actions::Action::from_cast_in_form(*card, form), verdict));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::actions;
    use crate::datalog;
    use crate::rules;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::THINK_TWICE;
    use crate::testing::TestResult;
    use magic_vocabulary::terms;

    use super::push_cast_actions;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.graveyard([THINK_TWICE]), P2]);
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            let facts = datalog::Solver::project_facts(answers, p1.id);
            let mut legal = actions::LegalActions {
                player: Some(p1.id),
                actions: Vec::new(),
                attackers: Vec::new(),
                blocks: Vec::new(),
            };
            push_cast_actions(
                answers,
                p1.id,
                &facts,
                &[*think_twice],
                &mut legal,
                &rules::ModificationsCache::new(&answers.rules),
            );
            assert!(legal.actions.contains(&(
                actions::Action::from_cast_in_form(*think_twice, terms::CastForm::Normal),
                rules::Legality::Illegal(vec![rules::Why::Restriction(
                    crate::events::cast::NOT_IN_HAND
                )]),
            )));
            assert!(legal.actions.contains(&(
                actions::Action::from_cast_in_form(
                    *think_twice,
                    terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0),
                ),
                rules::Legality::Legal,
            )));
        })
        .unwrap();
        Ok(())
    }
}
