use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use crate::zones;

pub fn known_subtypes(
    answers: &rules::Rules,
    entity: Entity,
    found: &bevy::ecs::world::EntityRef<'_>,
) -> Vec<vocabulary::terms::SubtypeId> {
    if found.contains::<cards::PhasedOut>() {
        return Vec::new();
    }
    if let Some(last_known) = found.get::<zones::LastKnown>() {
        return last_known.subtypes.iter_known().collect();
    }
    if let Some(effective) = found.get::<cards::EffectiveSubtypes>() {
        return effective.iter_known().collect();
    }
    answers.definitions.get(entity).map_or_else(
        |_| Vec::new(),
        |definition| definition.type_line.subtypes.clone(),
    )
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::LIBRARY;
    use crate::rules;
    use crate::testing::*;

    use super::known_subtypes;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.library([MOUNTAIN]), P2]);
        let [mountain] = game.player(p1).cards_in(LIBRARY).exactly::<1>(MOUNTAIN)?;
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let found = answers.entities.get(*mountain).unwrap();
                let subtypes = known_subtypes(&answers, *mountain, &found);
                assert!(
                    subtypes.contains(&vocabulary::terms::SubtypeId("205.3i/mountain")),
                    "a library Mountain's printed subtypes are known"
                );
            })
            .unwrap();
        Ok(())
    }
}
