use bevy::prelude::Entity;

use crate::players;
use crate::zones;

pub fn find(
    lookup: &zones::ZoneLookup,
    zone: impl Into<zones::ZoneName>,
    owner: Option<players::PlayerId>,
) -> Option<Entity> {
    let zone = zone.into();
    let is_shared_zone = matches!(zone, zones::ZoneName::Exile | zones::ZoneName::Stack);
    let found = lookup.iter().find_map(|(entity, found_zone, found_owner)| {
        if *found_zone != zone {
            return None;
        }
        if !is_shared_zone
            && let Some(owner) = owner
            && found_owner.is_none_or(|found_owner| **found_owner != owner)
        {
            bevy::log::trace!(target: "verdigris::400.1", ?zone, requested_owner = ?owner, zone_owner = ?found_owner.map(|owner| **owner), candidate = ?entity, reason = "owner mismatch", "find zone");
            return None;
        }
        Some(entity)
    });
    bevy::log::trace!(target: "verdigris::400.1", ?zone, requested_owner = ?owner, found = ?found, "find zone");
    found
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::players;
    use crate::testing::*;
    use crate::{EXILE, HAND, STACK};

    use super::find;
    use crate::zones;

    #[test]
    fn test_usage() {
        let (mut game, [p1, ..]) = MockGame::new([P1, P2]);
        let (stack, exile, hand) = (game.stack, game.exile, game.zone_entity(p1, HAND).unwrap());
        game.app
            .world_mut()
            .run_system_once(move |lookup: zones::ZoneLookup| {
                assert_eq!(find(&lookup, zones::ZoneName::Stack, None), Some(stack));
                assert_eq!(
                    find(&lookup, zones::ZoneName::Hand, Some(p1.id)),
                    Some(hand)
                );
                assert_eq!(
                    find(
                        &lookup,
                        zones::ZoneName::Stack,
                        Some(players::PlayerId(stack))
                    ),
                    Some(stack)
                );
                assert_eq!(find(&lookup, EXILE, None), Some(exile));
                assert_eq!(find(&lookup, EXILE, Some(p1.id)), Some(exile));
                assert_eq!(
                    find(&lookup, STACK, None),
                    find(&lookup, zones::ZoneName::Stack, None)
                );
            })
            .unwrap();
    }
}
