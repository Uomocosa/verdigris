use bevy::prelude::Entity;

use crate::actions;
use crate::testing;

pub fn declare_attackers_in_bands<const A: usize, const B: usize>(
    player_actions: testing::TestPlayerActions,
    bands: [[testing::TestCard; A]; B],
) -> testing::TestPlayerActions {
    let bands: Vec<Vec<Entity>> =
        bands.into_iter().map(|band| band.into_iter().map(Entity::from).collect()).collect();
    let attackers: Vec<Entity> = bands.iter().flatten().copied().collect();
    player_actions.act(actions::Action::DeclareAttackersInBands { attackers, bands })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::World;

    use crate::actions;
    use crate::testing;

    use super::declare_attackers_in_bands;

    #[test]
    fn test_usage() {
        let mut world = World::new();
        let caster = world.spawn_empty().id();
        let first = world.spawn_empty().id();
        let second = world.spawn_empty().id();

        assert_eq!(
            declare_attackers_in_bands(
                testing::TestPlayerActions::of(testing::TestPlayer::from_entity_and_seat(
                    caster,
                    testing::PlayerSeat(1)
                )),
                [[testing::TestCard(first), testing::TestCard(second)]],
            )
            .steps,
            vec![testing::PlayStep::Act(
                caster,
                actions::Action::DeclareAttackersInBands {
                    attackers: vec![first, second],
                    bands: vec![vec![first, second]],
                }
            )]
        );
    }
}
