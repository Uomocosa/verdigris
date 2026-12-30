use crate::abilities;
use crate::cards;
use crate::testing;

pub fn activated_ability(
    ability: testing::TestAbility,
    game: &testing::MockGame,
) -> Option<magic_vocabulary::terms::AbilityIndex> {
    if let testing::TestAbility::ActivatedAt { ability, .. } = ability {
        return Some(ability);
    }
    let testing::TestAbility::Activated { source } = ability else {
        return None;
    };
    let world = game.app.world();
    let face_down = world.get::<cards::FaceDown>(source);
    let position = world
        .get::<cards::CardDefinition>(source)
        .map(|definition| {
            cards::Characteristics::from_printed(definition, true)
                .with_face_down(face_down)
                .with_keyword_abilities()
                .activated_abilities
        })
        .and_then(|list| {
            list.iter()
                .position(|ability| matches!(ability, abilities::ActivatedAbility::Effect { .. }))
        });
    position.map_or(Some(magic_vocabulary::terms::AbilityIndex(0)), |position| {
        u32::try_from(position).ok().map(magic_vocabulary::terms::AbilityIndex)
    })
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::testing::*;
    use magic_vocabulary::terms::AbilityIndex;

    #[test]
    fn test_usage() -> TestResult {
        let (game, [p1, ..]) = MockGame::new([P1.battlefield([HATEFLAYER]), P2]);
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;

        assert_eq!(
            hateflayer.activated_ability().activated_ability(&game),
            Some(AbilityIndex(0))
        );
        assert_eq!(
            hateflayer.activated_ability_at(AbilityIndex(1)).activated_ability(&game),
            Some(AbilityIndex(1))
        );
        assert_eq!(hateflayer.ability().activated_ability(&game), None);
        Ok(())
    }
}
