use bevy::prelude::Entity;

use crate::players;
use crate::rules;
use crate::zones;

pub fn fused_usable(answers: &rules::Rules, spell: Entity, caster: players::PlayerId) -> bool {
    let in_hand_of_caster = answers
        .entities
        .get(spell)
        .ok()
        .and_then(|found| found.get::<zones::InZone>())
        .is_some_and(|in_zone| {
            answers.zones.get(**in_zone).is_ok_and(|(_, name, owner)| {
                *name == zones::ZoneName::Hand && owner.is_some_and(|owner| ***owner == *caster)
            })
        });
    in_hand_of_caster
        && answers.definitions.get(spell).is_ok_and(|definition| {
            definition.is_split()
                && definition.has_fuse()
                && !definition.aftermath_on(magic_vocabulary::terms::Face::Front)
                && !definition.aftermath_on(magic_vocabulary::terms::Face::Back)
        })
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::rules;
    use crate::testing::ALIVE_WELL;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use bevy::ecs::system::RunSystemOnce;

    use super::fused_usable;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.hand([ALIVE_WELL, GRIZZLY_BEARS]).graveyard([ALIVE_WELL]),
            P2,
        ]);
        let [in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(ALIVE_WELL)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [in_graveyard] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ALIVE_WELL)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(fused_usable(&answers, *in_hand, p1.id), "702.102a: in hand");
                assert!(!fused_usable(&answers, *bears, p1.id), "not a split card");
                assert!(
                    !fused_usable(&answers, *in_graveyard, p1.id),
                    "702.102a: from hand only"
                );
            })
            .unwrap();
        Ok(())
    }
}
