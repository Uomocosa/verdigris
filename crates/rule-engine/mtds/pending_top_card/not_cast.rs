use bevy::prelude::{Entity, Query};
use magic_vocabulary::terms;

use crate::EXILE;
use crate::stack;
use crate::zones;

pub fn not_cast(
    entry: &stack::PendingTopCard,
    lookup: &zones::ZoneLookup,
    in_zones: &Query<&zones::InZone>,
    left: &zones::LeftZoneLookup,
) -> Vec<Entity> {
    entry
        .cards
        .iter()
        .map(|card| left.current(*card))
        .filter(|card| match entry.kind {
            stack::PendingTopKind::Exile => {
                in_zones.get(*card).is_ok_and(|zone| lookup.contains(EXILE, **zone))
            }
            stack::PendingTopKind::Reveal => lookup
                .find(terms::ZoneName::from(entry.zone), Some(entry.player))
                .is_some_and(|library| in_zones.get(*card).is_ok_and(|held| **held == library)),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::LIBRARY;
    use crate::YOU;
    use crate::events;
    use crate::stack;
    use crate::testing::*;
    use crate::zones;
    use magic_vocabulary::logic::event::Event as _;

    use super::not_cast;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1.library([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let entry = stack::PendingTopCard {
            spell: *p1,
            source: *p1,
            player: p1.id,
            cause: events::Draw::ID,
            kind: stack::PendingTopKind::Reveal,
            zone: LIBRARY.of(YOU).into(),
            cards: vec![*bears],
            then: None,
            rest: None,
            outstanding: 0,
            found: None,
        };
        game.app
            .world_mut()
            .run_system_once(
                move |lookup: zones::ZoneLookup,
                      in_zones: bevy::prelude::Query<&zones::InZone>,
                      left: zones::LeftZoneLookup| {
                    assert_eq!(not_cast(&entry, &lookup, &in_zones, &left), vec![*bears]);
                },
            )
            .unwrap();
    }
}
