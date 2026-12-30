use bevy::prelude::Entity;
use magic_vocabulary::terms;

use crate::rules;
use crate::stack;
use crate::zones;

pub fn entering_choice_count(
    answers: &rules::Rules,
    id: terms::KeywordId,
    instance: u32,
    viewpoint: Option<Entity>,
) -> u32 {
    let count = |entity: Entity| {
        answers
            .entities
            .get(entity)
            .ok()
            .and_then(|e| e.get::<stack::EnteringChoicesMade>())
            .map_or(0, |m| m.count(id, instance))
    };
    let Some(subject) = viewpoint else {
        return 0;
    };
    let direct = count(subject);
    if direct > 0 {
        return direct;
    }
    answers
        .entities
        .iter()
        .find(|e| e.get::<zones::LeftZone>().is_some_and(|lz| **lz == subject))
        .map_or(0, |e| count(e.id()))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::entering_choice_count;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let id = terms::KeywordId("702.82/devour");
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(entering_choice_count(&answers, id, 0, None), 0);
                assert_eq!(entering_choice_count(&answers, id, 0, Some(*bears)), 0);
            })
            .unwrap();
        Ok(())
    }
}
