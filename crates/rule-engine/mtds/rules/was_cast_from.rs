use bevy::prelude::Entity;
use magic_vocabulary::terms;

use crate::rules;
use crate::stack;
use crate::zones;

pub fn was_cast_from(
    answers: &rules::Rules,
    zone: terms::ZoneName,
    viewpoint: Option<Entity>,
) -> bool {
    let from_zone = |entity: Entity| {
        answers
            .entities
            .get(entity)
            .ok()
            .and_then(|e| e.get::<stack::CastFromZone>())
            .and_then(|from| answers.zones.get(**from).ok())
            .is_some_and(|(_, name, _)| *name == zone)
    };
    viewpoint.is_some_and(|subject| {
        from_zone(subject)
            || answers
                .entities
                .iter()
                .find(|e| e.get::<zones::LeftZone>().is_some_and(|lz| **lz == subject))
                .is_some_and(|e| from_zone(e.id()))
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::rules;
    use crate::testing::CONSIGN_OBLIVION;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use magic_vocabulary::terms;

    use super::was_cast_from;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([GRIZZLY_BEARS]).graveyard([CONSIGN_OBLIVION]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [consign] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CONSIGN_OBLIVION)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(!was_cast_from(&answers, terms::ZoneName::Graveyard, None));
                assert!(!was_cast_from(
                    &answers,
                    terms::ZoneName::Graveyard,
                    Some(*bears)
                ));
                assert!(
                    !was_cast_from(&answers, terms::ZoneName::Graveyard, Some(*consign)),
                    "in the graveyard now is not cast from the graveyard"
                );
            })
            .unwrap();
        Ok(())
    }
}
