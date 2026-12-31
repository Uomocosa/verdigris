use magic_vocabulary::logic::Outcome;

use crate::Reply;
use crate::Waiting;
use crate::basic::structs::GuestQuestion;
use crate::guest::Guest;

pub trait IntoReply {
    fn into_reply(self) -> Reply;
}

impl IntoReply for Outcome {
    fn into_reply(self) -> Reply {
        Reply {
            outcome: self,
            questions: Vec::<GuestQuestion>::new(),
        }
    }
}

impl IntoReply for Result<Outcome, Waiting> {
    fn into_reply(self) -> Reply {
        match self {
            Ok(outcome) => outcome.into_reply(),
            Err(waiting) => Reply {
                outcome: Outcome::nothing(),
                questions: Guest::questions_of(&waiting),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use magic_vocabulary::logic::Outcome;
    use magic_vocabulary::terms;

    use crate::Waiting;
    use crate::basic::structs::PendingQuestion;

    use super::IntoReply;

    #[test]
    fn test_usage() {
        let reply = Outcome::nothing().into_reply();
        assert!(reply.outcome.is_empty());
        assert_eq!(reply.questions.len(), 0);
        let waiting = Waiting {
            questions: vec![PendingQuestion {
                id: terms::ChoiceId("test/choice"),
                player: terms::PlayerId(Entity::from_bits(2)),
                count: 1,
                among: vec![Entity::from_bits(10), Entity::from_bits(11)],
            }],
        };
        let reply = Err::<Outcome, Waiting>(waiting).into_reply();
        assert_eq!(reply.questions.len(), 1);
        assert_eq!(
            reply.questions.first().map(|question| question.player),
            Some(2)
        );
        assert!(reply.outcome.is_empty());
    }
}
