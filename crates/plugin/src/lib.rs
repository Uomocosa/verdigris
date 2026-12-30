extern crate self as verdigris_plugin;

mod apply_error;
#[path = "__basic__/mod.rs"]
mod basic;

pub use apply_error::ApplyError;
pub use basic::structs::{Answer, Call, PendingQuestion, Reply, Waiting};
pub use magic_vocabulary::logic::EventById;

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use magic_vocabulary::events;
    use magic_vocabulary::logic::ComponentIdentity as _;
    use magic_vocabulary::logic::EventById as Event;
    use magic_vocabulary::logic::event::Event as _;
    use magic_vocabulary::logic::{Action, Outcome};
    use magic_vocabulary::terms;

    use super::Call;

    #[test]
    fn test_usage() {
        fn lose_life_rule(loss: events::LoseLife) -> Outcome {
            let events::LoseLife {
                player,
                amount,
                then,
                ..
            } = loss;
            drop(then);
            player.life().decrease(amount)
        }

        let player = terms::PlayerId(Entity::from_bits(1));
        let call = Call {
            events: vec![Event::lose_life(player, 3)],
        };
        let bytes = postcard::to_allocvec(&call).unwrap();
        let guest_call: Call = postcard::from_bytes(&bytes).unwrap();
        let loss = guest_call.events.first().unwrap();
        assert_eq!(loss.id, events::LoseLife::ID);
        let typed = events::LoseLife::by(loss.player().unwrap(), loss.amount().unwrap());
        let outcome = lose_life_rule(typed);
        assert_eq!(
            outcome.actions,
            vec![Action::ChangeNumber {
                subject: *player,
                number: terms::Life::ID,
                delta: -3,
            }]
        );
        assert_eq!(Call::default().events.len(), 0);
    }
}
