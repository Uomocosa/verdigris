use crate::sdk;

pub fn plus(mut outcome: sdk::Outcome, other: &sdk::Outcome) -> sdk::Outcome {
    outcome.extend(other.iter().cloned());
    outcome
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::{Action, Outcome};

    use super::plus;

    #[test]
    fn test_usage() {
        let one = Outcome {
            actions: vec![Action::LoseGame {
                player: players::PlayerId(Entity::PLACEHOLDER),
            }],
        };
        let combined = plus(Outcome::nothing(), &one);
        assert_eq!(combined.len(), 1);
    }
}
