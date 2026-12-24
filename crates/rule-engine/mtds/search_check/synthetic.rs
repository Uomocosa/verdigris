use bevy::prelude::Entity;

use crate::actions;
use crate::events;
use crate::players;

pub fn synthetic(
    search: &actions::SearchCheck,
    player: players::PlayerId,
    source: Entity,
    found: Vec<Entity>,
) -> events::Search {
    events::Search {
        player,
        cause: search.cause,
        source,
        spell: search.spell,
        count: search.count,
        filter: search.filter.clone(),
        zone: search.zone,
        destination: search.destination,
        found,
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::HAND;
    use crate::LIBRARY;
    use crate::actions;
    use crate::effects;
    use crate::players;
    use crate::rules;
    use vocabulary::terms::arg_ref::YOU;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_raw_u32(1).unwrap());
        let found = Entity::from_raw_u32(2).unwrap();
        let search = actions::SearchCheck {
            cause: rules::EventId("701.23/search"),
            spell: Entity::PLACEHOLDER,
            count: 1,
            filter: effects::Filter::permanent(),
            zone: LIBRARY.of(YOU),
            destination: HAND.of(YOU),
        };
        let event = search.synthetic(player, Entity::PLACEHOLDER, vec![found]);
        assert_eq!(event.player, player);
        assert_eq!(event.found, vec![found]);
        assert_eq!(event.count, 1);
    }
}
