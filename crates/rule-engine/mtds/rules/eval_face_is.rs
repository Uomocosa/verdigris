use bevy::prelude::Entity;

use crate::rules;
use magic_vocabulary::terms;

pub fn eval_face_is(answers: &rules::Rules, face: terms::Face, viewpoint: Option<Entity>) -> bool {
    let up = viewpoint.and_then(|subject| {
        answers.definitions.get(subject).ok().map(magic_vocabulary::logic::CardDefinition::up)
    });
    bevy::log::trace!(
        target: "verdigris::712.8",
        ?face,
        ?viewpoint,
        up = ?up,
        "face answer read"
    );
    up == Some(face)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::eval_face_is;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([TAVERN_RUFFIAN]), P2]);
        let [tavern] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAVERN_RUFFIAN)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_face_is(&answers, terms::Face::Front, Some(*tavern)));
                assert!(!eval_face_is(&answers, terms::Face::Back, Some(*tavern)));
                assert!(!eval_face_is(&answers, terms::Face::Front, None));
            })
            .unwrap();
        Ok(())
    }
}
