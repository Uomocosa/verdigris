use bevy::prelude::{Entity, Has};
use verdigris_rule_engine::cards;
use verdigris_rule_engine::testing;
use verdigris_rule_engine::zones;

use crate::CardSnapshot;

pub fn from_zone(
    game: &mut testing::MockGame,
    player: testing::TestPlayer,
    zone: zones::Zone,
) -> Vec<CardSnapshot> {
    let zone_entity = game.zone_entity(player, zone);
    game.with_query::<(
        Entity,
        &cards::CardDefinition,
        &zones::InZone,
        Has<cards::Tapped>,
    ), _>(|found| {
        found
            .iter()
            .filter(|(_, _, in_zone, _)| Some(***in_zone) == zone_entity)
            .map(|(entity, definition, _, tapped)| CardSnapshot {
                entity,
                name: definition.name.as_str().to_owned(),
                tapped,
                power_toughness: definition.power_toughness,
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::HAND;

    use crate::EngineHost;

    use super::from_zone;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        assert_eq!(from_zone(&mut host.game, player, HAND).len(), 7);
    }
}
