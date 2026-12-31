use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::system::{Local, SystemChangeTick, SystemParam};
use bevy::prelude::World;
use std::any::TypeId;

use crate::plugins;
use magic_vocabulary::logic::event::Event;
use std::collections::HashMap;

#[derive(SystemParam)]
pub struct Events<'w, 's> {
    pub world: &'w World,
    pub now: SystemChangeTick,
    pub seen: Local<'s, HashMap<TypeId, plugins::Seen>>,
}

#[atomic_delegates]
impl Events<'_, '_> {
    #[must_use]
    pub fn attempt<E: Event + Clone>(&mut self) -> Vec<E> {}

    #[must_use]
    pub fn resolve<E: Event + Clone>(&mut self) -> Vec<E> {}

    #[must_use]
    pub fn did<E: Event + Clone>(&mut self) -> Vec<E> {}
}

#[cfg(test)]
mod tests {
    use bevy::ecs::message::MessageRegistry;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, World};

    use crate::Resolve;
    use magic_vocabulary::logic::event::Event;

    use crate::events;
    use crate::players;

    use super::Events;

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
            .run_system_once(|mut events: Events| {
                let first = events.resolve::<events::Mill>();
                let again = events.resolve::<events::Mill>();
                assert_eq!(first.len(), 1);
                assert_eq!(
                    again.len(),
                    1,
                    "no mut, and asking twice in one run gives the same events"
                );
                assert_eq!(first.first().map_or(0, |mill| mill.amount), 5);
            })
            .unwrap();
    }
}
