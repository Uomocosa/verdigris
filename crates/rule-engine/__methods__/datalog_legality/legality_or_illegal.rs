use vocabulary::rules::traits::event::Event;

use crate::legality;
use crate::players;
use crate::rules;

pub fn legality_or_illegal<E: Event>(
    answers: &rules::Rules,
    event: &E,
    viewer: players::PlayerId,
    failure: &mut legality::LegalityFailure,
) -> Option<rules::Legality> {
    match legality::DatalogLegality::legality(answers, event, viewer) {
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
            let mut failure = legality::LegalityFailure::default();
            let event = events::Play {
                card: *forest,
                player: p1.id,
            };
            assert_eq!(
                legality_or_illegal(answers, &event, p1.id, &mut failure),
                Some(rules::Legality::Legal)
            );
            assert!(failure.is_empty());
        })
        .unwrap();
        Ok(())
    }
}
