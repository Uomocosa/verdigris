use crate::Waiting;
use crate::basic::structs::{Call, Reply};
use crate::events::Events;
use crate::guest::Guest;
use magic_vocabulary::logic::Outcome;

pub fn game_and_events<G, F>(input: &[u8], mut rule: F) -> Vec<u8>
where
    G: serde::de::DeserializeOwned + Default,
    F: FnMut(&G, &Events) -> Result<Outcome, Waiting>,
{
    let call: Call<G> = postcard::from_bytes(input).unwrap_or_default();
    let events = Events {
        events: call.events,
    };
    let reply = match rule(&call.game, &events) {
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
    use crate::events::Events;
    use magic_vocabulary::logic::{EventById, Outcome};
    use magic_vocabulary::terms;

    use super::game_and_events;

    #[test]
    fn test_usage() {
        fn asks(_game: &String, events: &Events) -> Result<Outcome, Waiting> {
            if events.events.len() == 1 {
                return Ok(Outcome::nothing());
            }
            Err(Waiting {
                questions: vec![PendingQuestion {
                    id: terms::ChoiceId("test/choice"),
                    player: terms::PlayerId(Entity::from_bits(2)),
                    count: 1,
                    among: vec![Entity::from_bits(1), Entity::from_bits(3)],
                }],
            })
        }
        let input = postcard::to_allocvec(&Call {
            events: vec![EventById::lose_game(terms::PlayerId(Entity::from_bits(2)))],
            game: String::new(),
        })
        .unwrap();
        let reply: Reply =
            postcard::from_bytes(&game_and_events::<String, _>(&input, asks)).unwrap();
        assert_eq!(reply.questions.len(), 0);
        assert!(reply.outcome.is_empty());
    }
}
