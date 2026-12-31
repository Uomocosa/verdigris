use std::collections::BTreeMap;

use bevy::prelude::{App, Entity};

use crate::RulesPlugin;
use crate::cards;
use crate::players;
use crate::testing;
use crate::turns;
use crate::zones;
use crate::{BATTLEFIELD, COMMAND_ZONE, GRAVEYARD, HAND, LIBRARY};

pub fn spawn_game(
    builder: &testing::GameBuilder,
    players: &[testing::PlayerSetup],
) -> (testing::MockGame, Vec<players::PlayerId>) {
    for (index, setup) in players.iter().enumerate() {
        assert!(
            setup.seat == index.saturating_add(1),
            "MockGame: P{} listed in position {}",
            setup.seat,
            index.saturating_add(1)
        );
    }
    let active_seats: Vec<usize> =
        players.iter().filter_map(|setup| setup.active.then_some(setup.seat)).collect();
    assert!(
        active_seats.len() <= 1,
        "MockGame: P{} and P{} are both marked .active(); mark at most one",
        active_seats.first().copied().unwrap_or_default(),
        active_seats.get(1).copied().unwrap_or_default()
    );

    let mut app = App::new();
    app.add_plugins(RulesPlugin);
    let plugin_error = RulesPlugin::apply_plugins(&mut app, &builder.plugins).err();
    if std::env::var("RUST_LOG").is_ok() {
        app.add_plugins(bevy::log::LogPlugin::default());
    }
    let entities = testing::GameBuilder::spawn_players(&mut app, players);

    let zone_maps: Vec<BTreeMap<zones::ZoneName, Entity>> = entities
        .iter()
        .map(|player| {
            let zone_names: [zones::ZoneName; 5] =
                [*LIBRARY, *HAND, *BATTLEFIELD, *GRAVEYARD, *COMMAND_ZONE];
            zone_names
                .into_iter()
                .map(|zone| {
                    let zone_entity = app.world_mut().spawn((zone, cards::Owner(*player))).id();
                    bevy::log::trace!(target: "verdigris::400.1", ?zone, owner = ?*player, entity = ?zone_entity, "spawn zone");
                    (zone, zone_entity)
                })
                .collect()
        })
        .collect();
    let stack = app.world_mut().spawn((zones::ZoneName::Stack,)).id();
    let exile = app.world_mut().spawn((zones::ZoneName::Exile,)).id();
    bevy::log::trace!(target: "verdigris::400.1", ?stack, ?exile, "spawn shared zones");

    for (index, (player, setup)) in entities.iter().zip(players).enumerate() {
        let Some(player_zones) = zone_maps.get(index) else {
            continue;
        };
        let hand = player_zones.get(&*HAND).copied().unwrap_or(Entity::PLACEHOLDER);
        for definition in setup.hand.iter().flatten().cloned() {
            let _ = app.world_mut().spawn((definition, zones::InZone(hand), cards::Owner(*player)));
        }

        let battlefield = player_zones.get(&*BATTLEFIELD).copied().unwrap_or(Entity::PLACEHOLDER);
        testing::GameBuilder::spawn_battlefield(&mut app, *player, setup, battlefield, &entities);
        testing::GameBuilder::spawn_tapped_battlefield(&mut app, *player, setup, battlefield);

        testing::GameBuilder::spawn_graveyard(&mut app, *player, setup, player_zones);
        testing::GameBuilder::spawn_command_zone(&mut app, *player, setup, player_zones);
        testing::GameBuilder::spawn_companion(&mut app, *player, setup);
        testing::GameBuilder::spawn_exile(&mut app, *player, setup, exile);

        testing::GameBuilder::spawn_library(&mut app, *player, setup, player_zones);
        testing::GameBuilder::spawn_attraction_deck(&mut app, *player, setup, player_zones);
    }

    let active = entities
        .get(players.iter().position(|setup| setup.active).unwrap_or(0))
        .copied()
        .unwrap_or(players::PlayerId(Entity::PLACEHOLDER));
    app.insert_resource(turns::TurnState::from(turns::Turn {
        number: builder.turn_number,
        active,
        step: builder.step,
    }));
    app.insert_resource(turns::TurnOrder::from(entities.clone()));
    app.world_mut().write_message(turns::MulligansComplete);

    let game = testing::MockGame {
        plugin_error,
        players: entities.clone(),
        zones: zone_maps,
        stack,
        exile,
        app,
        recorded_actions: Vec::new(),
    };
    (game, entities)
}

#[cfg(test)]
mod tests {
    use crate::testing::*;
    use crate::turns;
    use crate::zones;

    use super::spawn_game;

    #[test]
    fn test_usage() {
        let builder = GameBuilder::default();
        let (game, entities) = spawn_game(&builder, &[P1, P2.active()]);

        assert_eq!(entities.len(), 2);
        assert_eq!(game.life(*entities[0]), 20);
        let turn = game.turn();
        assert_eq!(turn.active, entities[1]);
        assert_eq!(game.priority_player(), None);
        assert_eq!(game.app.world().resource::<turns::TurnOrder>().len(), 2);
        assert_eq!(
            game.get::<zones::ZoneName>(game.stack),
            Some(zones::ZoneName::Stack)
        );
        assert_eq!(
            game.get::<zones::ZoneName>(game.exile),
            Some(zones::ZoneName::Exile)
        );
        assert_ne!(game.exile, game.stack);
    }
}
