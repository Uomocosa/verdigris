use magic_vocabulary::logic::Outcome;

use crate::sdk;

pub trait IntoOutcome {
    fn into_outcome(self) -> (Outcome, Vec<sdk::PendingQuestion>);
}

impl IntoOutcome for Outcome {
    fn into_outcome(self) -> (Outcome, Vec<sdk::PendingQuestion>) {
        (self, Vec::new())
    }
}

impl IntoOutcome for (Outcome, Vec<sdk::PendingQuestion>) {
    fn into_outcome(self) -> (Outcome, Vec<sdk::PendingQuestion>) {
        self
    }
}

impl IntoOutcome for Result<Outcome, sdk::Waiting> {
    fn into_outcome(self) -> (Outcome, Vec<sdk::PendingQuestion>) {
        match self {
            Ok(outcome) => (outcome, Vec::new()),
            Err(waiting) => (Outcome::nothing(), waiting.questions),
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use magic_vocabulary::logic::Outcome;

    use crate::players;

    use crate::sdk::traits::into_outcome::IntoOutcome as _;
    use crate::sdk::{PendingQuestion, Waiting};

    #[test]
    fn test_usage() {
        assert_eq!(
            Outcome::nothing().into_outcome(),
            (Outcome::nothing(), Vec::new())
        );
        let waiting = Waiting {
            questions: vec![PendingQuestion {
                player: players::PlayerId(Entity::PLACEHOLDER),
                count: 1,
                among: vec![Entity::PLACEHOLDER],
            }],
        };
        let (outcome, questions) = Err::<Outcome, Waiting>(waiting).into_outcome();
        assert!(outcome.is_empty());
        assert_eq!(questions.len(), 1);
    }
}
