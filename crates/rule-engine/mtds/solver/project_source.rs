use frogmyr::Facts;
use frogmyr::Value;

use crate::datalog;
use crate::players;
use crate::rules;

pub fn project_source(
    answers: &datalog::Answers,
    _viewer: players::PlayerId,
    facts: &mut Facts,
    _modifications: &rules::ModificationsCache<'_, '_, '_>,
) {
    if let Some(ruleset) = answers.rulesets.iter().next() {
        for source in ruleset.cards.keys() {
            #[rustfmt::skip]
            let _ = facts.add(datalog::Solver::SOURCE, vec![Value::Entity(*source)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::players;
    use crate::rules;
    use crate::testing::LLANOWAR_ELVES;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use frogmyr::Facts;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::project_source;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([LLANOWAR_ELVES]), P2]);
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            project_source(
                answers,
                players::PlayerId(*p1),
                &mut facts,
                &rules::ModificationsCache::new(&answers.rules),
            );
            let expected: Vec<Value> =
                answers.rulesets.iter().next().map_or_else(Vec::new, |ruleset| {
                    ruleset.cards.keys().map(|source| Value::Entity(*source)).collect()
                });
            let found: Vec<Value> = facts
                .matching(&datalog::Solver::SOURCE, &[Term::Var("S")])
                .iter()
                .map(|row| row[0])
                .collect();
            assert_eq!(found, expected);
        })
        .unwrap();
        Ok(())
    }
}
