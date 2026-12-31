use magic_vocabulary::logic::Outcome;

use crate::plugins;

pub trait IntoOutcome {
    fn into_outcome(self) -> (Outcome, Vec<plugins::PendingQuestion>);
}

impl IntoOutcome for Outcome {
    fn into_outcome(self) -> (Outcome, Vec<plugins::PendingQuestion>) {
        (self, Vec::new())
    }
}

impl IntoOutcome for (Outcome, Vec<plugins::PendingQuestion>) {
    fn into_outcome(self) -> (Outcome, Vec<plugins::PendingQuestion>) {
        self
    }
}

impl IntoOutcome for Result<Outcome, plugins::Waiting> {
    fn into_outcome(self) -> (Outcome, Vec<plugins::PendingQuestion>) {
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

    use crate::plugins::traits::into_outcome::IntoOutcome as _;
    use crate::plugins::{PendingQuestion, Waiting};

    #[test]
    fn test_usage() {
        assert_eq!(
            Outcome::nothing().into_outcome(),
            (Outcome::nothing(), Vec::new())
        );
        let waiting = Waiting {
            questions: vec![PendingQuestion {
                id: magic_vocabulary::terms::ChoiceId("test/choice"),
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
