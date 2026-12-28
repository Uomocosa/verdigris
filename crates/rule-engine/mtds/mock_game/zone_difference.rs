use crate::cards;
use crate::players;
use crate::testing;
use crate::zones;

pub fn zone_difference(
    game: &testing::MockGame,
    player: players::PlayerId,
    zone: zones::ZoneName,
    expected: &[cards::CardDefinition],
) -> Option<String> {
    let mut expected_names: Vec<String> = expected
        .iter()
        .filter_map(|definition| definition.names().first().map(|name| name.as_str().to_owned()))
        .collect();
    let mut found_names: Vec<String> = if zone == zones::ZoneName::Battlefield {
        let world = game.app.world();
        let battlefield_zones: Vec<_> = world
            .iter_entities()
            .filter(|entity| {
                entity
                    .get::<zones::ZoneName>()
                    .is_some_and(|found| *found == zones::ZoneName::Battlefield)
            })
            .map(|entity| entity.id())
            .collect();
        let found: Vec<String> = world
            .iter_entities()
            .filter(|entity| {
                entity
                    .get::<zones::InZone>()
                    .is_some_and(|in_zone| battlefield_zones.contains(&**in_zone))
                    && entity
                        .get::<cards::Controller>()
                        .is_some_and(|controller| **controller == player)
            })
            .filter_map(|entity| entity.get::<cards::CardDefinition>())
            .filter_map(|definition| {
                definition.names().first().map(|name| name.as_str().to_owned())
            })
            .collect();
        bevy::log::trace!(target: "verdigris::400.1", ?zone, queried_controller = ?player, cards = found.len(), counted_by = "controller", "zone_difference found cards");
        found
    } else {
        game.cards_in_zone(player, zone)
            .iter()
            .filter_map(|object| match object {
                testing::ZoneObject::Card { names, .. } => {
                    names.first().map(|name| name.as_str().to_owned())
                }
                testing::ZoneObject::Trigger { .. } => None,
            })
            .collect()
    };
    expected_names.sort();
    found_names.sort();
    if expected_names == found_names {
        None
    } else {
        Some(format!(
            "expected [{}], found [{}]",
            expected_names.join(", "),
            found_names.join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::testing::*;

    use super::zone_difference;

    #[test]
    fn test_usage() {
        let (game, [p1, ..]) = MockGame::new([P1.hand([LIGHTNING_BOLT]), P2]);
        assert_eq!(
            zone_difference(
                &game,
                p1.id,
                crate::zones::ZoneName::Hand,
                &[cards::CardDefinition::from(LIGHTNING_BOLT)]
            ),
            None
        );
        assert_eq!(
            zone_difference(
                &game,
                p1.id,
                crate::zones::ZoneName::Hand,
                &[cards::CardDefinition::from(GRIZZLY_BEARS)]
            ),
            Some("expected [Grizzly Bears], found [Lightning Bolt]".to_string())
        );
    }
}
