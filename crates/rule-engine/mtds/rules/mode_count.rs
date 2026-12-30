use bevy::prelude::Entity;
use magic_vocabulary::terms;

use crate::effects;
use crate::rules;

pub fn mode_count(answers: &rules::Rules, spell: Entity, modes: &terms::Modes) -> terms::ModeCount {
    for modification in answers.mods(spell) {
        if let effects::Modification::ModeCount(count) = modification {
            bevy::log::trace!(
                target: "verdigris::700.2a",
                ?spell,
                ?count,
                printed = ?modes.count,
                "700.2: an ability of the spell says how many modes are chosen"
            );
            return count;
        }
    }
    modes.count
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::rules;
    use crate::testing::TestResult;
    use crate::testing::{MockGame, P1, P2, THUNDER_MAGIC};
    use magic_vocabulary::terms;

    use super::mode_count;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([THUNDER_MAGIC]), P2]);
        let [thunder_magic] = game.player(p1).cards_in(HAND).exactly::<1>(THUNDER_MAGIC)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let definition = answers.definitions.get(*thunder_magic).unwrap();
                let modes = definition.spell_ability().and_then(|effect| effect.modes()).unwrap();
                assert_eq!(modes.count, terms::ModeCount::exactly(0));
                assert_eq!(
                    mode_count(&answers, *thunder_magic, modes),
                    terms::ModeCount::one(),
                    "702.183a: tiered says “Choose one”, not the card"
                );
            })
            .unwrap();
        Ok(())
    }
}
