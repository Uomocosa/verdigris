use crate::abilities;
use crate::cards;
use crate::testing;

pub fn activated_ability(
    ability: testing::TestAbility,
    game: &testing::MockGame,
) -> Option<vocabulary::terms::AbilityIndex> {
    match ability {
        testing::TestAbility::ActivatedAt { ability, .. } => Some(ability),
        testing::TestAbility::Activated { source } => game
            .app
            .world()
            .get::<cards::CardDefinition>(source)
            .and_then(|definition| {
                definition
                    .activated_abilities()
                    .cloned()
                    .chain(definition.keywords().flat_map(|keyword| {
                        keyword.abilities().into_iter().filter_map(
                            |modification| match modification {
                                abilities::Modification::Activated(ability) => Some(*ability),
                                _ => None,
                            },
                        )
                    }))
                    .position(|ability| {
                        matches!(ability, abilities::ActivatedAbility::Effect { .. })
                    })
            })
            .map_or(Some(vocabulary::terms::AbilityIndex(0)), |position| {
                u32::try_from(position).ok().map(vocabulary::terms::AbilityIndex)
            }),
        testing::TestAbility::Only { .. } | testing::TestAbility::Mana { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::testing::*;
    use vocabulary::terms::AbilityIndex;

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
