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
    use crate::sdk::{Action, CardId, Outcome};

    use super::from_iterator_from_iter_self;

    #[test]
    fn test_usage() {
        let outcome = from_iterator_from_iter_self([Outcome {
            actions: vec![Action::PutIntoZone {
                card: CardId(1),
                zone: crate::sdk::Destination::Graveyard,
            }],
        }]);
        assert_eq!(outcome.len(), 1);
    }
}
