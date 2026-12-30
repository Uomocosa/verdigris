use bevy::prelude::Entity;

use crate::events;
use crate::rules;

pub fn matches_banding_quality(
    answers: &rules::Rules,
    quality: &magic_vocabulary::logic::Filter,
    holder: Entity,
    candidate: Entity,
) -> bool {
    let context = events::AbilityContext {
        spell_or_ability: holder,
    };
    answers.eval(quality, &context, Some(candidate))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;

    use super::matches_banding_quality;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2.battlefield([FOREST])]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let creatures = magic_vocabulary::card_text::creature();
                assert!(matches_banding_quality(
                    &answers, &creatures, *bears, *bears
                ));
                assert!(!matches_banding_quality(
                    &answers, &creatures, *bears, *forest
                ));
            })
            .unwrap();
        Ok(())
    }
}
