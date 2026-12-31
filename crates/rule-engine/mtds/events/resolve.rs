use std::any::TypeId;

use bevy::ecs::message::Messages;
use magic_vocabulary::logic::event::Event;

use crate::Resolve;
use crate::plugins;

pub fn resolve<E: Event + Clone>(events: &mut plugins::Events) -> Vec<E> {
    let run = events.now.this_run();
    let Some(messages) = events.world.get_resource::<Messages<Resolve<E>>>() else {
        return Vec::new();
    };
    let range = {
        let seen = &mut *events.seen;
        let end = messages.len().saturating_add(messages.oldest_message_count());
        let entry = seen.entry(TypeId::of::<Resolve<E>>()).or_insert(plugins::Seen {
            run,
            from: 0,
            to: end,
        });
        if entry.run != run {
            *entry = plugins::Seen {
                run,
                from: entry.to,
                to: end,
            };
        }
        entry.from..entry.to
    };
    range
        .filter_map(|index| messages.get_message(index).map(|(message, _)| (**message).clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::message::MessageRegistry;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, World};

    use crate::Resolve;
    use crate::events;
    use crate::players;
    use crate::plugins;
    use magic_vocabulary::logic::event::Event as _;

    use super::resolve;

    #[test]
    fn test_usage() {
        let mut world = World::new();
        MessageRegistry::register_message::<Resolve<events::Mill>>(&mut world);
        let player = players::PlayerId(Entity::PLACEHOLDER);
        world.write_message(Resolve(events::Mill {
            player,
            amount: 5,
            cause: events::Mill::ID,
        }));
        world
            .run_system_once(|mut events: plugins::Events| {
                let first = resolve::<events::Mill>(&mut events);
                let again = resolve::<events::Mill>(&mut events);
                assert_eq!(first.len(), 1);
                assert_eq!(
                    again.len(),
                    first.len(),
                    "asking twice gives the same events"
                );
                assert_eq!(first.first().map_or(0, |mill| mill.amount), 5);
            })
            .unwrap();
    }
}
