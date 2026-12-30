extern crate self as verdigris_plugin;

mod apply_error;
#[path = "__basic__/mod.rs"]
mod basic;
pub mod events;
mod game;
mod guest;
mod player;
#[path = "__traits__/mod.rs"]
pub mod traits;

#[path = "../mtds/mod.rs"]
mod mtds;

pub use apply_error::ApplyError;
pub use basic::structs::{
    Call, GuestAnswer, GuestQuestion, PendingQuestion, Permanent, PlayerSnapshot, Reply, Waiting,
};
pub use events::Events;
pub use game::Game;
pub use guest::Guest;
pub use magic_vocabulary::logic::EventById;
pub use player::Player;

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use magic_vocabulary::logic::EventById as Event;
    use magic_vocabulary::terms;

    use super::{Call, Game, Reply};

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::from_bits(1));
        let call = Call {
            events: vec![Event::lose_life(player, 3)],
            game: Game::default(),
        };
        let bytes = postcard::to_allocvec(&call).unwrap();
        let guest_call: Call = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(guest_call, call);
        assert_eq!(Call::default().events.len(), 0);
        let reply = Reply::default();
        let reply_bytes = postcard::to_allocvec(&reply).unwrap();
        let guest_reply: Reply = postcard::from_bytes(&reply_bytes).unwrap();
        assert_eq!(guest_reply, reply);
        assert!(guest_reply.outcome.is_empty());
        assert_eq!(guest_reply.questions.len(), 0);
    }
}
