use atomic_delegate_macros::atomic_delegates;

use crate::sdk;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Controller;

#[atomic_delegates]
impl Controller {
    #[must_use]
    pub fn choose(self, count: u32, groups: &sdk::Groups) -> sdk::Question {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::constants::CONTROLLER;
    use crate::players;
    use crate::sdk::{Card, Groups, Name};

    #[test]
    fn test_usage() {
        let card = Card::new(
            Entity::from_bits(1),
            Name::default(),
            players::PlayerId(Entity::from_bits(2)),
        );
        let question = CONTROLLER.choose(
            1,
            &Groups {
                groups: vec![vec![card]],
            },
        );
        assert_eq!(question.count, 1);
        assert_eq!(question.groups.len(), 1);
    }
}
