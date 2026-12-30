use crate::logic;

pub fn from_iterator_from_iter_self<T: IntoIterator<Item = logic::Outcome>>(
    iter: T,
) -> logic::Outcome {
    let mut outcome = logic::Outcome::nothing();
    for one in iter {
        outcome.extend(one.iter().cloned());
    }
    outcome
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::{Action, Outcome};
    use crate::terms;

    use super::from_iterator_from_iter_self;

    #[test]
    fn test_usage() {
        let one = Outcome {
            actions: vec![Action::LoseGame {
                player: terms::PlayerId(Entity::PLACEHOLDER),
            }],
        };
        let combined = from_iterator_from_iter_self([one]);
        assert_eq!(combined.len(), 1);
    }
}
