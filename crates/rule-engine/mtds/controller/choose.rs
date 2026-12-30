use crate::sdk;

pub fn choose(_controller: sdk::Controller, count: u32, groups: &sdk::Groups) -> sdk::Question {
    sdk::Question {
        count,
        groups: groups.groups.clone(),
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::constants::CONTROLLER;
    use crate::players;
    use crate::sdk::{Card, Groups, Name};

    use super::choose;

    #[test]
    fn test_usage() {
        let card = Card::new(
            Entity::from_bits(1),
            Name::default(),
            players::PlayerId(Entity::from_bits(2)),
        );
        let groups = Groups {
            groups: vec![vec![card]],
        };
        let question = choose(CONTROLLER, 1, &groups);
        assert_eq!(question.count, 1);
        assert_eq!(question.groups, groups.groups);
    }
}
