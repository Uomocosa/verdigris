use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use magic_vocabulary::terms;

pub fn eval_has_designation(
    answers: &rules::Rules,
    designation: terms::Designation,
    viewpoint: Option<Entity>,
) -> bool {
    viewpoint.is_some_and(|subject| {
        answers.entities.get(subject).is_ok_and(|entity| {
            entity.get::<cards::Designations>().is_some_and(|held| held.contains(designation))
        })
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::RENOWNED;
    use crate::rules;
    use crate::testing::*;

    use super::eval_has_designation;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(!eval_has_designation(&answers, RENOWNED, Some(*bears)));
                assert!(!eval_has_designation(&answers, RENOWNED, None));
            })
            .unwrap();
        Ok(())
    }
}
