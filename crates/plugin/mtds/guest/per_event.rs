use crate::basic::structs::{Call, GuestQuestion, Reply};
use crate::traits::heard::Heard;
use magic_vocabulary::logic::Outcome;
use magic_vocabulary::logic::event::Event;

pub fn per_event<E, G, F>(input: &[u8], mut rule: F) -> Vec<u8>
where
    E: Heard + Event,
    G: serde::de::DeserializeOwned + Default,
    F: FnMut(E) -> Outcome,
{
    let call: Call<G> = postcard::from_bytes(input).unwrap_or_default();
    let outcome: Outcome =
        call.events.iter().filter_map(|event| E::heard(event)).map(&mut rule).collect();
    let reply = Reply {
        outcome,
        questions: Vec::<GuestQuestion>::new(),
    };
    postcard::to_allocvec(&reply).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::basic::structs::{Call, Reply};
    use magic_vocabulary::events::LoseLife;
    use magic_vocabulary::logic::{Action, EventById, Outcome};
    use magic_vocabulary::terms;

    use super::per_event;

    #[test]
    fn test_usage() {
        fn lose_life(loss: LoseLife) -> Outcome {
            let LoseLife {
                player,
                amount,
                then,
                ..
            } = loss;
            drop(then);
            player.life().decrease(amount)
        }

        let call = Call {
            events: vec![
                EventById::lose_life(terms::PlayerId(Entity::from_bits(1)), 3),
                EventById::lose_life(terms::PlayerId(Entity::from_bits(2)), 1),
            ],
            game: (),
        };
        let input = postcard::to_allocvec(&call).unwrap();
        let reply: Reply =
            postcard::from_bytes(&per_event::<LoseLife, (), _>(&input, lose_life)).unwrap();
        assert_eq!(reply.outcome.actions.len(), 2);
        assert!(matches!(
            reply.outcome.actions.first(),
            Some(Action::ChangeNumber { delta: -3, .. })
        ));
        let empty = postcard::to_allocvec(&Call::<()>::default()).unwrap();
        let empty_reply: Reply =
            postcard::from_bytes(&per_event::<LoseLife, (), _>(&empty, lose_life)).unwrap();
        assert!(empty_reply.outcome.is_empty());
    }
}
