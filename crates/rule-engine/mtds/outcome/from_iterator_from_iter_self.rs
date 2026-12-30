use crate::sdk;

pub fn from_iterator_from_iter_self<T: IntoIterator<Item = sdk::Outcome>>(iter: T) -> sdk::Outcome {
    let mut outcome = sdk::Outcome::nothing();
    for one in iter {
        outcome.extend(one.iter().cloned());
    }
    outcome
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::{Action, Outcome};

    use super::from_iterator_from_iter_self;

    #[test]
    fn test_usage() {
        let one = Outcome {
            actions: vec![Action::LoseGame {
                player: players::PlayerId(Entity::PLACEHOLDER),
            }],
        };
        let combined = from_iterator_from_iter_self([one]);
        assert_eq!(combined.len(), 1);
    }
}
