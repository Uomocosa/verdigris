use crate::actions;
use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::players;
use crate::rules;

pub fn legality_with_proposal<E: DatalogEvent>(
    answers: &datalog::Answers,
    event: &E,
    viewer: players::PlayerId,
    assignments: &[actions::BlockAssignment],
) -> Result<Option<rules::Legality>, datalog::TranslationError> {
    let facts = datalog::Solver::project_facts_with_blocking(answers, viewer, assignments);
    datalog::Solver::legality_with_facts(answers, event, viewer, &facts)
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::datalog;
    use crate::events;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;

    use super::legality_with_proposal;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [attacker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [blocker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let event = events::DeclareBlocker {
            blocker: *blocker,
            attacker: *attacker,
            player: p2.id,
        };
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality_with_proposal(answers, &event, p2.id, &[]),
                datalog::Solver::legality(answers, &event, p2.id)
            );
        })
        .unwrap();
        Ok(())
    }
}
