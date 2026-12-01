use crate::terms;
use bevy::prelude::Resource;
use derive_more::{Deref, From};

#[derive(Resource, Debug, Clone, PartialEq, Eq, Deref, From)]
pub struct TurnOrder(Vec<terms::PlayerId>);

impl TurnOrder {
    pub fn starting_from(
        &self,
        first: terms::PlayerId,
    ) -> impl Iterator<Item = terms::PlayerId> + '_ {
        let start = self.iter().position(|player| *player == first).unwrap_or(0);
        self.iter().copied().cycle().skip(start).take(self.len())
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use bevy::prelude::Entity;

    use super::TurnOrder;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::from_raw_u32(1).unwrap());
        let second = terms::PlayerId(Entity::from_raw_u32(2).unwrap());
        let third = terms::PlayerId(Entity::from_raw_u32(3).unwrap());
        let fourth = terms::PlayerId(Entity::from_raw_u32(4).unwrap());
        let outsider = terms::PlayerId(Entity::from_raw_u32(5).unwrap());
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
