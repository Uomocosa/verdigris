use crate::sdk;

pub fn except(groups: sdk::Groups, kept: &[sdk::Card]) -> sdk::All {
    sdk::All {
        cards: groups.groups.into_iter().flatten().filter(|card| !kept.contains(card)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::{Card, Groups, Name};

    use super::except;

    #[test]
    fn test_usage() {
        let controller = players::PlayerId(Entity::from_bits(2));
        let kept_card = Card::new(Entity::from_bits(1), Name::default(), controller);
        let other = Card::new(Entity::from_bits(3), Name::default(), controller);
        let groups = Groups {
            groups: vec![vec![kept_card.clone(), other.clone()]],
        };
        assert_eq!(except(groups, &[kept_card]).cards, vec![other]);
    }
}
