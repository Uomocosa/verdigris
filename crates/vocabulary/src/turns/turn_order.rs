use bevy::prelude::Resource;
use derive_more::{Deref, From};

use crate::players;

#[derive(Resource, Debug, Clone, PartialEq, Eq, Deref, From)]
pub struct TurnOrder(Vec<players::PlayerId>);

impl TurnOrder {
    pub fn starting_from(
        &self,
        first: players::PlayerId,
    ) -> impl Iterator<Item = players::PlayerId> + '_ {
        let start = self.iter().position(|player| *player == first).unwrap_or(0);
        self.iter().copied().cycle().skip(start).take(self.len())
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;

    use super::TurnOrder;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_raw_u32(1).unwrap());
        let second = players::PlayerId(Entity::from_raw_u32(2).unwrap());
        let third = players::PlayerId(Entity::from_raw_u32(3).unwrap());
        let fourth = players::PlayerId(Entity::from_raw_u32(4).unwrap());
        let outsider = players::PlayerId(Entity::from_raw_u32(5).unwrap());
        let order = TurnOrder::from(vec![player, second, third, fourth]);

        assert_eq!(
            order.starting_from(player).collect::<Vec<_>>(),
            [player, second, third, fourth]
        );
        assert_eq!(
            order.starting_from(fourth).collect::<Vec<_>>(),
            [fourth, player, second, third]
        );
        assert_eq!(
            order.starting_from(outsider).collect::<Vec<_>>(),
            [player, second, third, fourth]
        );
    }
}
