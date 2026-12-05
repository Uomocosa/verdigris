use frogmyr::Facts;
use frogmyr::Value;

use crate::actions;
use crate::legality;
use crate::players;
use crate::rules;

pub fn project_facts_with_blocking(
    answers: &rules::Rules,
    viewer: players::PlayerId,
    assignments: &[actions::BlockAssignment],
) -> Facts {
    let mut facts = legality::DatalogLegality::project_facts(answers, viewer);
    for assignment in assignments {
        let _ = facts.add(
            legality::DatalogLegality::BLOCKING,
            vec![
                Value::Entity(assignment.blocker.to_bits()),
                Value::Entity(assignment.attacker.to_bits()),
            ],
        );
    }
    facts
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::legality;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use frogmyr::Value;

    use super::project_facts_with_blocking;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [attacker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [blocker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let assignment = actions::BlockAssignment {
            blocker: blocker.into(),
            attacker: attacker.into(),
        };
        game.read_rules(|answers, _legal| {
            let facts = project_facts_with_blocking(answers, p2.id, &[assignment]);
            assert!(facts.contains(
                &legality::DatalogLegality::BLOCKING,
                &[
                    Value::Entity(blocker.to_bits()),
                    Value::Entity(attacker.to_bits()),
                ]
            ));
            let untouched = project_facts_with_blocking(answers, p2.id, &[]);
            assert!(!untouched.contains(
                &legality::DatalogLegality::BLOCKING,
                &[
                    Value::Entity(blocker.to_bits()),
                    Value::Entity(attacker.to_bits()),
                ]
            ));
        })
        .unwrap();
        Ok(())
    }
}
