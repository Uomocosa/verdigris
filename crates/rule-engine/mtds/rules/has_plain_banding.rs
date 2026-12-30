use bevy::prelude::Entity;

use crate::rules;

pub fn has_plain_banding(answers: &rules::Rules, creature: Entity) -> bool {
    answers
        .characteristics(creature, false)
        .bandings
        .iter()
        .any(|banding| banding.quality.is_none())
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;

    use super::has_plain_banding;

    #[test]
    fn test_usage() -> TestResult {
        const BENALISH_HERO: Card = Card::from_reference(magic_vocabulary::testing::BENALISH_HERO);
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([BENALISH_HERO, GRIZZLY_BEARS]), P2]);
        let [hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BENALISH_HERO)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(has_plain_banding(&answers, *hero), "702.22b: plain banding");
                assert!(!has_plain_banding(&answers, *bears), "no banding");
            })
            .unwrap();
        Ok(())
    }
}
