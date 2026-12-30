use crate::logic;

pub fn plus(mut outcome: logic::Outcome, other: &logic::Outcome) -> logic::Outcome {
    outcome.extend(other.iter().cloned());
    outcome
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::{Action, Outcome};
    use crate::terms;

    use super::plus;

    #[test]
    fn test_usage() {
        let one = Outcome {
            actions: vec![Action::LoseGame {
                player: terms::PlayerId(Entity::PLACEHOLDER),
            }],
        };
        let combined = plus(Outcome::nothing(), &one);
        assert_eq!(combined.len(), 1);
    }
}
