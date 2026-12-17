use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::players;
use crate::rules;

pub fn legality_or_illegal<E: DatalogEvent>(
    answers: &datalog::Answers,
    event: &E,
    viewer: players::PlayerId,
    failures: &mut datalog::TranslationFailures,
) -> Option<rules::Legality> {
    match datalog::Solver::legality(answers, event, viewer) {
        Ok(answer) => answer,
        Err(error) => {
            failures.push(error);
            Some(rules::Legality::Illegal(vec![rules::Why::NotPerformable]))
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;

    use super::legality_or_illegal;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            let mut failures = datalog::TranslationFailures::default();
            let event = events::Play {
                card: *forest,
                player: p1.id,
            };
            assert_eq!(
                legality_or_illegal(answers, &event, p1.id, &mut failures),
                Some(rules::Legality::Legal)
            );
            assert!(failures.is_empty());
        })
        .unwrap();
        Ok(())
    }
}
