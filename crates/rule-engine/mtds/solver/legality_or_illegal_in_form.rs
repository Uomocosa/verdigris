use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;

pub fn legality_or_illegal_in_form(
    answers: &datalog::Answers,
    event: &events::Cast,
    viewer: players::PlayerId,
    failures: &mut datalog::TranslationFailures,
    form: magic_vocabulary::terms::CastForm,
) -> Option<rules::Legality> {
    let facts = datalog::Solver::project_facts(answers, viewer);
    match datalog::Solver::legality_with_facts_in_form(answers, event, viewer, &facts, form) {
        Ok(answer) => answer,
        Err(error) => {
            failures.push(error);
            Some(rules::Legality::Illegal(vec![rules::Why::NotPerformable]))
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::THINK_TWICE;
    use crate::testing::TestResult;
    use magic_vocabulary::terms;

    use super::legality_or_illegal_in_form;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.graveyard([THINK_TWICE]), P2]);
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            let event = events::Cast {
                spell: *think_twice,
                caster: p1.id,
            };
            let mut failures = datalog::TranslationFailures::default();
            assert_eq!(
                legality_or_illegal_in_form(
                    answers,
                    &event,
                    p1.id,
                    &mut failures,
                    terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0),
                ),
                Some(rules::Legality::Legal),
            );
            assert!(failures.is_empty());
            assert_eq!(
                legality_or_illegal_in_form(
                    answers,
                    &event,
                    p1.id,
                    &mut failures,
                    terms::CastForm::Normal,
                ),
                Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                    events::cast::NOT_IN_HAND
                )])),
            );
        })
        .unwrap();
        Ok(())
    }
}
