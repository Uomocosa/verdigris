use crate::cards;
use crate::players;
use crate::testing;
use crate::zones;

pub fn cards_in_zone(
    game: &testing::MockGame,
    player: players::PlayerId,
    zone: impl Into<zones::ZoneName>,
) -> Vec<testing::ZoneObject> {
    let zone = zone.into();
    let world = game.app.world();
    let is_shared_zone = matches!(zone, zones::ZoneName::Exile | zones::ZoneName::Stack);
    let Some(zone_entity) = world
        .iter_entities()
        .find(|entity| {
            entity.get::<zones::ZoneName>().is_some_and(|found| *found == zone)
                && if is_shared_zone {
                    entity.get::<cards::Owner>().is_none()
                } else {
                    entity.get::<cards::Owner>().is_some_and(|owner| **owner == player)
                }
        })
        .map(|entity| entity.id())
    else {
        bevy::log::trace!(target: "verdigris::400.1", ?zone, queried_owner = ?player, found = false, "cards_in_zone resolved zone");
        return Vec::new();
    };
    bevy::log::trace!(target: "verdigris::400.1", ?zone, queried_owner = ?player, found = true, zone_entity = ?zone_entity, "cards_in_zone resolved zone");
    let objects: Vec<_> = world
        .iter_entities()
        .filter(|entity| {
            entity.get::<zones::InZone>().is_some_and(|in_zone| **in_zone == zone_entity)
                && (!is_shared_zone
                    || entity.get::<cards::Owner>().is_some_and(|owner| **owner == player))
        })
        .filter_map(|entity| {
            let definition = entity.get::<cards::CardDefinition>()?;
            Some(testing::ZoneObject::Card {
                card: testing::TestCard(entity.id()),
                names: definition.names().iter().map(|name| (*name).clone()).collect(),
            })
        })
        .collect();
    bevy::log::trace!(target: "verdigris::400.1", ?zone, queried_owner = ?player, cards = objects.len(), is_shared_zone, "cards_in_zone found cards");
    objects
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::testing::*;

    use super::cards_in_zone;

    #[test]
    fn test_usage() {
        let (game, [p1, ..]) = MockGame::new([P1.hand([LIGHTNING_BOLT, LIGHTNING_BOLT]), P2]);
        let found = cards_in_zone(&game, p1.id, HAND);
        assert_eq!(found.len(), 2);
        let names: Vec<_> = found
            .iter()
            .filter_map(|object| match object {
                ZoneObject::Card { names, .. } => names.first().map(|name| name.as_str()),
                ZoneObject::Trigger { .. } => None,
            })
            .collect();
        assert_eq!(names, ["Lightning Bolt", "Lightning Bolt"]);
        assert_eq!(cards_in_zone(&game, p1.id, BATTLEFIELD).len(), 0);
    }
}
