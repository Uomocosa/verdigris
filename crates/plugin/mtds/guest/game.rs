use crate::Waiting;
use crate::basic::structs::{Call, Reply};
use crate::guest::Guest;
use magic_vocabulary::logic::Outcome;

pub fn game<G, F>(input: &[u8], mut rule: F) -> Vec<u8>
where
    G: serde::de::DeserializeOwned + Default,
    F: FnMut(&G) -> Result<Outcome, Waiting>,
{
    let call: Call<G> = postcard::from_bytes(input).unwrap_or_default();
    let reply = match rule(&call.game) {
        Ok(outcome) => Reply {
            outcome,
            questions: Vec::new(),
        },
        Err(waiting) => Reply {
            outcome: Outcome::nothing(),
            questions: Guest::questions_of(&waiting),
        },
    };
    postcard::to_allocvec(&reply).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::Waiting;
    use crate::basic::structs::{Call, PendingQuestion, Reply};
    use magic_vocabulary::logic::Outcome;
    use magic_vocabulary::terms;

    use super::game;

    #[test]
    fn test_usage() {
        fn asks(_game: &String) -> Result<Outcome, Waiting> {
            Err(Waiting {
                questions: vec![PendingQuestion {
                    id: terms::ChoiceId("test/choice"),
                    player: terms::PlayerId(Entity::from_bits(1)),
                    count: 1,
                    among: vec![Entity::from_bits(10), Entity::from_bits(11)],
                }],
            })
        }
        let input = postcard::to_allocvec(&Call {
            events: Vec::new(),
            game: String::new(),
        })
        .unwrap();
        let reply: Reply = postcard::from_bytes(&game::<String, _>(&input, asks)).unwrap();
        assert_eq!(reply.questions.len(), 1);
        assert_eq!(
            reply.questions.first().map(|question| question.player),
            Some(1)
        );
        assert_eq!(
            reply.questions.first().map(|question| question.count),
            Some(1)
        );
        assert_eq!(
            reply.questions.first().map(|question| question.among.clone()),
            Some(vec![10, 11])
        );
        assert!(reply.outcome.is_empty());
    }
}
