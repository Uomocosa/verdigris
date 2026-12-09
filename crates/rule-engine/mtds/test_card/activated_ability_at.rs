use crate::testing;

pub fn activated_ability_at(
    card: testing::TestCard,
    ability: vocabulary::terms::AbilityIndex,
) -> testing::TestAbility {
    testing::TestAbility::ActivatedAt {
        source: *card,
        ability,
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use vocabulary::terms::AbilityIndex;

    use crate::testing;

    use super::activated_ability_at;

    #[test]
    fn test_usage() {
        let card = testing::TestCard(Entity::PLACEHOLDER);
        assert_eq!(
            activated_ability_at(card, AbilityIndex(1)),
            testing::TestAbility::ActivatedAt {
                source: Entity::PLACEHOLDER,
                ability: AbilityIndex(1),
            }
        );
    }
}
