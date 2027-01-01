extern crate self as verdigris_plugin;

mod apply_error;
#[path = "__basic__/mod.rs"]
mod basic;
pub mod events;
mod guest;
mod listed_rule;
mod read_error;
mod rules;
#[path = "__traits__/mod.rs"]
pub mod traits;
mod wasm_rules;

#[allow(clippy::same_length_and_capacity)]
pub mod wit {
    wit_bindgen::generate!({ inline: "
        package verdigris:plugin;
        world plugin {
            import read: func(question: list<u8>) -> result<list<u8>, string>;
            export answer: func(rule: string, call: list<u8>) -> result<list<u8>, string>;
        }
    ", pub_export_macro: true, default_bindings_module: "verdigris_plugin::wit" });
}

#[path = "../mtds/mod.rs"]
mod mtds;

pub use apply_error::ApplyError;
pub use basic::constants::CARDS_RULE;
pub use basic::structs::{Call, GuestAnswer, GuestQuestion, PendingQuestion, Reply, Waiting};
pub use basic::type_aliases::RuleList;
pub use events::Events;
pub use guest::Guest;
pub use listed_rule::ListedRule;
pub use magic_vocabulary::logic::EventById;
pub use read_error::ReadError;

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use magic_vocabulary::logic::EventById as Event;
    use magic_vocabulary::terms;

    use super::{Call, Reply};

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::from_bits(1));
        let call = Call {
            events: vec![Event::lose_life(player, 3)],
            game: (),
        };
        let bytes = postcard::to_allocvec(&call).unwrap();
        let guest_call: Call<()> = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(guest_call, call);
        assert_eq!(Call::<()>::default().events.len(), 0);
        let reply = Reply::default();
        let reply_bytes = postcard::to_allocvec(&reply).unwrap();
        let guest_reply: Reply = postcard::from_bytes(&reply_bytes).unwrap();
        assert_eq!(guest_reply, reply);
        assert!(guest_reply.outcome.is_empty());
        assert_eq!(guest_reply.questions.len(), 0);
    }
}
