use bevy::prelude::Entity;
use magic_vocabulary::terms;

use crate::rules;
use crate::stack;
use crate::zones;

pub fn paid_alternative_cost(
    answers: &rules::Rules,
    id: terms::KeywordId,
    instance: u32,
    viewpoint: Option<Entity>,
) -> bool {
    let paid = |entity: Entity| {
        answers
            .entities
            .get(entity)
            .ok()
            .and_then(|e| e.get::<stack::CastWithAlternativeCost>())
            .is_some_and(|m| {
                m.id == id && (instance == terms::ANY_INSTANCE || m.instance == instance)
            })
    };
    viewpoint.is_some_and(|subject| {
        paid(subject)
            || answers
                .entities
                .iter()
                .find(|e| e.get::<zones::LeftZone>().is_some_and(|lz| **lz == subject))
                .is_some_and(|e| paid(e.id()))
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::paid_alternative_cost;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let id = terms::KeywordId("702.74a/evoke");
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(!paid_alternative_cost(&answers, id, 0, None));
                assert!(!paid_alternative_cost(&answers, id, 0, Some(*bears)));
            })
            .unwrap();
        Ok(())
    }
}
