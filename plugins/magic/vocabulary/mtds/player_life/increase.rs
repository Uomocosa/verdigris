use crate::logic;
use crate::logic::component_identity::ComponentIdentity as _;
use crate::terms;

pub fn increase(life: logic::PlayerLife, amount: u32) -> logic::Outcome {
    let delta = i32::try_from(amount).unwrap_or(i32::MAX);
    logic::Outcome {
        actions: vec![logic::Action::ChangeNumber {
            subject: *life.player,
            number: terms::Life::ID,
            delta,
        }],
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::component_identity::ComponentIdentity as _;
    use crate::logic::{Action, PlayerLife};
    use crate::terms;

    use super::increase;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        assert_eq!(
            increase(PlayerLife { player }, 2).actions,
            vec![Action::ChangeNumber {
                subject: *player,
                number: terms::Life::ID,
                delta: 2,
            }]
        );
    }
}
