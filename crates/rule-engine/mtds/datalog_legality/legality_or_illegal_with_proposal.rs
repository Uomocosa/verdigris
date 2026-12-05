use vocabulary::logic::event::Event;

use crate::actions;
use crate::legality;
use crate::players;
use crate::rules;

pub fn legality_or_illegal_with_proposal<E: Event>(
    answers: &rules::Rules,
    event: &E,
    viewer: players::PlayerId,
    failure: &mut legality::LegalityFailure,
    assignments: &[actions::BlockAssignment],
) -> Option<rules::Legality> {
    match legality::DatalogLegality::legality_with_proposal(answers, event, viewer, assignments) {
        Ok(answer) => answer,
        Err(error) => {
            failure.push(error);
            Some(rules::Legality::Illegal(vec![rules::Why::NotPerformable]))
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::events;
    use crate::legality;
    use crate::players;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;

    use super::legality_or_illegal_with_proposal;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            let mut failure = legality::LegalityFailure::default();
            let event = events::Play {
                card: *forest,
                player: players::PlayerId(*p1),
            };
            assert_eq!(
                legality_or_illegal_with_proposal(answers, &event, p1.id, &mut failure, &[]),
                legality::DatalogLegality::legality_or_illegal(
                    answers,
                    &event,
                    p1.id,
                    &mut failure
                )
            );
            assert!(failure.is_empty());
        })
        .unwrap();
        Ok(())
    }
}
