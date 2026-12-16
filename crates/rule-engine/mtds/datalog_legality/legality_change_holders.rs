use std::collections::HashSet;

use bevy::prelude::Entity;

use crate::effects;
use crate::rules;

pub fn legality_change_holders(answers: &rules::Rules) -> HashSet<Entity> {
    let mut holders = HashSet::new();
    for found in answers.entities.iter() {
        let entity = found.id();
        let has_legality_change = answers.mods(entity).into_iter().any(|modification| {
            let effects::Modification::Rule(change) = modification else {
                return false;
            };
            matches!(
                change.change,
                rules::Change::Allow { .. } | rules::Change::Restrict { .. }
            )
        });
        if has_legality_change {
            holders.insert(entity);
        }
    }
    holders
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;

    use super::legality_change_holders;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) =
            MockGame::new([P1.battlefield([WALL_OF_STONE, GRIZZLY_BEARS]), P2]);
        let [wall] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALL_OF_STONE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let holders = legality_change_holders(&answers);
                assert!(holders.contains(&*wall));
                assert!(!holders.contains(&*bears));
            })
            .unwrap();
        Ok(())
    }
}
