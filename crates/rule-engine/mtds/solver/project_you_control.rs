use frogmyr::Facts;
use frogmyr::Value;

use crate::cards;
use crate::datalog;
use crate::players;
use crate::rules;

pub fn project_you_control(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
    facts: &mut Facts,
    _modifications: &rules::ModificationsCache<'_, '_, '_>,
) {
    for entity in datalog::Solver::visible_entities(&answers.rules, viewer) {
        let is_controlled_by_viewer = answers
            .rules
            .entities
            .get(entity)
            .ok()
            .and_then(|found| found.get::<cards::Controller>())
            .is_some_and(|controller| **controller == viewer);
        if is_controlled_by_viewer {
            let _ = facts.add(
                datalog::Solver::YOU_CONTROL,
                vec![Value::Entity(entity.to_bits())],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::datalog;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use frogmyr::Facts;
    use frogmyr::Value;

    use super::project_you_control;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([GRIZZLY_BEARS]).hand([FOREST]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            project_you_control(
                answers,
                players::PlayerId(*p1),
                &mut facts,
                &rules::ModificationsCache::new(&answers.rules),
            );
            assert!(facts.contains(
                &datalog::Solver::YOU_CONTROL,
                &[Value::Entity(bears.to_bits())]
            ));
            assert!(!facts.contains(
                &datalog::Solver::YOU_CONTROL,
                &[Value::Entity(forest.to_bits())]
            ));
        })
        .unwrap();
        Ok(())
    }
}
