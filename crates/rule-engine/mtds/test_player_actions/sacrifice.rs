use bevy::prelude::Entity;

use crate::actions;
use crate::testing;

pub fn sacrifice<const N: usize>(
    player_actions: testing::TestPlayerActions,
    cards: [testing::TestCard; N],
) -> testing::TestPlayerActions {
    player_actions.act(actions::Action::Choose(
        cards.into_iter().map(Entity::from).collect(),
    ))
}

#[cfg(test)]
mod tests {
    use bevy::prelude::World;

    use crate::actions;
    use crate::testing;

    use super::sacrifice;

    #[test]
    fn test_usage() {
        let mut world = World::new();
        let caster = world.spawn_empty().id();
        let card = world.spawn_empty().id();

        assert_eq!(
            sacrifice(
                testing::TestPlayerActions::of(testing::TestPlayer::from_entity_and_seat(
                    caster,
                    testing::PlayerSeat(1)
                )),
                [testing::TestCard(card)]
            )
            .steps,
            vec![testing::PlayStep::Act(
                caster,
                actions::Action::Choose(vec![card])
            )]
        );
    }
}
