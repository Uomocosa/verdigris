use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// One player's life total, as a number a rule can change (119.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerLife {
    pub player: terms::PlayerId,
}

#[atomic_delegates]
impl PlayerLife {
    /// Decrease this player's life by `amount` (119.3).
    #[must_use]
    pub fn decrease(self, amount: u32) -> logic::Outcome {}

    /// Increase this player's life by `amount` (119.3).
    #[must_use]
    pub fn increase(self, amount: u32) -> logic::Outcome {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::Action;
    use crate::logic::component_identity::ComponentIdentity as _;
    use crate::terms;

    use super::PlayerLife as Life;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let life = Life { player };
        assert_eq!(
            life.decrease(3).actions,
            vec![Action::ChangeNumber {
                subject: *player,
                number: terms::Life::ID,
                delta: -3,
            }]
        );
        assert_eq!(
            life.increase(2).actions,
            vec![Action::ChangeNumber {
                subject: *player,
                number: terms::Life::ID,
                delta: 2,
            }]
        );
    }
}
