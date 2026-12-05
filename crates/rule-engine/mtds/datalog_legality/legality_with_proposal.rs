use vocabulary::logic::event::Event;

use crate::actions;
use crate::legality;
use crate::players;
use crate::rules;

pub fn legality_with_proposal<E: Event>(
    answers: &rules::Rules,
    event: &E,
    viewer: players::PlayerId,
    assignments: &[actions::BlockAssignment],
) -> Result<Option<rules::Legality>, legality::TranslationError> {
    let facts =
        legality::DatalogLegality::project_facts_with_blocking(answers, viewer, assignments);
    legality::DatalogLegality::legality_with_facts(answers, event, viewer, &facts)
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::events;
    use crate::legality;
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
                legality::DatalogLegality::legality(answers, &event, p2.id)
            );
        })
        .unwrap();
        Ok(())
    }
}
