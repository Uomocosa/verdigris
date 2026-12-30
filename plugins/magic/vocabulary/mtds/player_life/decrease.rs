use crate::logic;
use crate::logic::component_identity::ComponentIdentity as _;
use crate::terms;

pub fn decrease(life: logic::PlayerLife, amount: u32) -> logic::Outcome {
    let delta = i32::try_from(amount).unwrap_or(i32::MAX).saturating_neg();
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

    use super::decrease;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        assert_eq!(
            decrease(PlayerLife { player }, 3).actions,
            vec![Action::ChangeNumber {
                subject: *player,
                number: terms::Life::ID,
                delta: -3,
            }]
        );
    }
}
