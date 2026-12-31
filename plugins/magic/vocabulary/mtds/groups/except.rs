use crate::logic;
use crate::terms;

pub fn except(groups: logic::Groups, kept: &[terms::Card]) -> logic::All {
    logic::All {
        cards: groups.groups.into_iter().flatten().filter(|card| !kept.contains(card)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::Groups;
    use crate::terms::{Card, Name, PlayerId};

    use super::except;

    #[test]
    fn test_usage() {
        let controller = PlayerId(Entity::from_bits(2));
        let kept_card = Card::new(Entity::from_bits(1), Name::default(), controller, None);
        let other = Card::new(Entity::from_bits(3), Name::default(), controller, None);
        let groups = Groups {
            groups: vec![vec![kept_card.clone(), other.clone()]],
        };
        assert_eq!(except(groups, &[kept_card]).cards, vec![other]);
    }
}
