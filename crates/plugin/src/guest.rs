use atomic_delegate_macros::atomic_delegates;

use crate::Waiting;
use crate::basic::structs::GuestQuestion;
use crate::events::Events;
use crate::traits::heard::Heard;
use magic_vocabulary::logic::Outcome;
use magic_vocabulary::logic::event::Event;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Guest;

#[atomic_delegates]
impl Guest {
    pub fn per_event<E, G, F>(input: &[u8], rule: F) -> Vec<u8>
    where
        E: Heard + Event,
        G: serde::de::DeserializeOwned + Default,
        F: FnMut(E) -> Outcome,
    {
    }

    pub fn game<G, F>(input: &[u8], rule: F) -> Vec<u8>
    where
        G: serde::de::DeserializeOwned + Default,
        F: FnMut(&G) -> Result<Outcome, Waiting>,
    {
    }

    pub fn game_and_events<G, F>(input: &[u8], rule: F) -> Vec<u8>
    where
        G: serde::de::DeserializeOwned + Default,
        F: FnMut(&G, &Events) -> Result<Outcome, Waiting>,
    {
    }
}

#[atomic_delegates]
impl Guest {
    pub(crate) fn questions_of(waiting: &Waiting) -> Vec<GuestQuestion> {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::Waiting;
    use crate::basic::structs::PendingQuestion;
    use crate::guest::Guest;
    use magic_vocabulary::terms;

    #[test]
    fn test_usage() {
        let waiting = Waiting {
            questions: vec![PendingQuestion {
                id: magic_vocabulary::terms::ChoiceId("test/choice"),
                player: terms::PlayerId(Entity::from_bits(2)),
                count: 1,
                among: vec![Entity::from_bits(10), Entity::from_bits(11)],
            }],
        };
        let questions = Guest::questions_of(&waiting);
        assert_eq!(questions.len(), 1);
        assert_eq!(questions.first().map(|question| question.player), Some(2));
        assert_eq!(
            questions.first().map(|question| question.among.clone()),
            Some(vec![10, 11])
        );
    }
}
