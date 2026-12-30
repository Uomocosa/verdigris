use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use magic_vocabulary::terms;

pub fn eval_name_is(
    answers: &rules::Rules,
    name: &terms::CardName,
    viewpoint: Option<Entity>,
) -> bool {
    let Some(subject) = viewpoint else {
        return false;
    };
    let Ok(entity) = answers.entities.get(subject) else {
        return false;
    };
    if entity.get::<cards::FaceDown>().is_some() {
        return false;
    }
    entity.get::<cards::CardDefinition>().is_some_and(|definition| definition.name == *name)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::rules;
    use crate::testing::*;

    use super::eval_name_is;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let _ = game.app.world_mut().run_system_once(move |answers: rules::Rules| {
            let bears_name = cards::CardName("Grizzly Bears".to_owned());
            assert!(eval_name_is(&answers, &bears_name, Some(*bears)));
            assert!(!eval_name_is(
                &answers,
                &cards::CardName("Mountain".to_owned()),
                Some(*bears)
            ));
            assert!(!eval_name_is(&answers, &bears_name, None));
        });
        Ok(())
    }
}
