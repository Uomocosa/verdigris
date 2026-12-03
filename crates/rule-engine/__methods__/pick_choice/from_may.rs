use std::collections::BTreeSet;

use bevy::prelude::Entity;

use crate::MAY;
use crate::actions;
use crate::players;

pub fn from_may(
    player: players::PlayerId,
    candidate: Entity,
    source: Option<Entity>,
) -> actions::PickChoice {
    actions::PickChoice {
        id: MAY,
        player,
        source,
        among: actions::Candidates::Fixed(BTreeSet::from([candidate])),
        count: actions::Count::up_to(1),
        ordered: false,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::HAND;
    use crate::MAY;
    use crate::actions;
    use crate::testing::*;

    use super::from_may;

    #[test]
    fn test_usage() {
        let (game, [p1, ..]) = MockGame::new([P1, P2]);
        let card = game.zone_entity(p1, HAND).unwrap();
        let choice = from_may(p1.id, card, None);
        assert_eq!(choice.id, MAY);
        assert_eq!(choice.player, p1.id);
        assert_eq!(choice.source, None);
        assert_eq!(choice.count, actions::Count::up_to(1));
        assert_eq!(choice.fixed(), Some(&BTreeSet::from([card])));
    }
}
