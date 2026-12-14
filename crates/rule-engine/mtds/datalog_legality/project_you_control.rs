use frogmyr::Facts;
use frogmyr::Value;

use crate::cards;
use crate::legality;
use crate::players;
use crate::rules;

pub fn project_you_control(answers: &rules::Rules, viewer: players::PlayerId, facts: &mut Facts) {
    for entity in legality::DatalogLegality::visible_entities(answers, viewer) {
        let is_controlled_by_viewer = answers
            .entities
            .get(entity)
            .ok()
            .and_then(|found| found.get::<cards::Controller>())
            .is_some_and(|controller| **controller == viewer);
        if is_controlled_by_viewer {
            let _ = facts.add(
                legality::DatalogLegality::YOU_CONTROL,
                vec![Value::Entity(entity.to_bits())],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::legality;
    use crate::players;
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
            project_you_control(answers, players::PlayerId(*p1), &mut facts);
            assert!(facts.contains(
                &legality::DatalogLegality::YOU_CONTROL,
                &[Value::Entity(bears.to_bits())]
            ));
            assert!(!facts.contains(
                &legality::DatalogLegality::YOU_CONTROL,
                &[Value::Entity(forest.to_bits())]
            ));
        })
        .unwrap();
        Ok(())
    }
}
