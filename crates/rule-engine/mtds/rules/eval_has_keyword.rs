use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use crate::zones;
use magic_vocabulary::terms;

pub fn eval_has_keyword(
    answers: &rules::Rules,
    id: terms::KeywordId,
    viewpoint: Option<Entity>,
    look_back: bool,
) -> bool {
    viewpoint.is_some_and(|subject| {
        answers.entities.get(subject).is_ok_and(|entity| {
            let last_known = look_back.then(|| entity.get::<zones::LastKnown>()).flatten();
            let on_battlefield = entity.contains::<cards::OnBattlefield>();
            bevy::log::trace!(
                target: "verdigris::613.1",
                ?subject,
                ?id,
                look_back,
                has_last_known = last_known.is_some(),
                on_battlefield,
                "keyword answer read"
            );
            if let Some(last_known) = last_known {
                return last_known.keywords.iter().any(|keyword| keyword.id == id);
            }
            on_battlefield
                && answers
                    .characteristics(subject, false)
                    .keywords
                    .iter()
                    .any(|keyword| keyword.id == id)
        })
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::keywords;
    use crate::rules;
    use crate::testing::*;

    use super::eval_has_keyword;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([WIND_DRAKE, GRIZZLY_BEARS]), P2]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_has_keyword(
                    &answers,
                    keywords::flying().id,
                    Some(*drake),
                    false
                ));
                assert!(!eval_has_keyword(
                    &answers,
                    keywords::flying().id,
                    Some(*bears),
                    false
                ));
                assert!(!eval_has_keyword(
                    &answers,
                    keywords::flying().id,
                    None,
                    false
                ));
            })
            .unwrap();
        Ok(())
    }
}
