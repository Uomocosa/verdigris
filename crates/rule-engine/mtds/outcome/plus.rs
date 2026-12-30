use crate::sdk;

pub fn plus(mut outcome: sdk::Outcome, other: &sdk::Outcome) -> sdk::Outcome {
    outcome.extend(other.iter().cloned());
    outcome
}

#[cfg(test)]
mod tests {
    use crate::sdk::{Action, CardId, Outcome};

    use super::plus;

    #[test]
    fn test_usage() {
        let outcome = plus(
            Outcome::nothing(),
            &Outcome {
                actions: vec![Action::PutIntoZone {
                    card: CardId(1),
                    zone: crate::sdk::Destination::Graveyard,
                }],
            },
        );
        assert_eq!(outcome.len(), 1);
    }
}
