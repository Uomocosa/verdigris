use std::collections::BTreeMap;

use bevy::prelude::{App, Entity};

use crate::COMMAND_ZONE;
use crate::FACE_DOWN_CONSPIRACY;
use crate::cards;
use crate::players;
use crate::testing;
use crate::zones;

pub fn spawn_command_zone(
    app: &mut App,
    player: players::PlayerId,
    setup: &testing::PlayerSetup,
    player_zones: &BTreeMap<zones::ZoneName, Entity>,
) {
    let command_zone = player_zones.get(&*COMMAND_ZONE).copied().unwrap_or(Entity::PLACEHOLDER);
    for definition in setup.command_zone.iter().cloned() {
        let _ = app.world_mut().spawn((
            definition,
            zones::InZone(command_zone),
            cards::Owner(player),
        ));
    }
    for definition in setup.commanders.iter().cloned() {
        let _ = app.world_mut().spawn((
            definition,
            zones::InZone(command_zone),
            cards::Owner(player),
            cards::Commander,
        ));
    }
    for (definition, chosen_names) in setup.hidden_agenda.iter().cloned() {
        let mut designations = cards::Designations::default();
        designations.insert(FACE_DOWN_CONSPIRACY);
        let _ = app.world_mut().spawn((
            definition,
            zones::InZone(command_zone),
            cards::Owner(player),
            cards::HiddenAgendaNames(chosen_names),
            designations,
        ));
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use bevy::prelude::{App, Entity, With};

    use crate::COMMAND_ZONE;
    use crate::cards;
    use crate::players;
    use crate::testing::*;
    use crate::zones;

    use super::spawn_command_zone;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        let player = players::PlayerId(app.world_mut().spawn_empty().id());
        let command_zone = app.world_mut().spawn_empty().id();
        let player_zones = BTreeMap::from([(zones::ZoneName::Command, command_zone)]);
        let setup = P1
            .commanders([GRIZZLY_BEARS])
            .command_zone([MURDER])
            .hidden_agenda(IMMEDIATE_ACTION, "Grizzly Bears");

        spawn_command_zone(&mut app, player, &setup, &player_zones);

        let mut found = app
            .world_mut()
            .query_filtered::<(Entity, &cards::Owner, &zones::InZone), With<cards::CardDefinition>>(
            );
        let found: Vec<(Entity, players::PlayerId, Entity)> = found
            .iter(app.world())
            .map(|(entity, owner, in_zone)| (entity, **owner, **in_zone))
            .collect();
        assert_eq!(found.len(), 3);
        assert!(found.iter().all(|(_, owner, zone)| *owner == player && *zone == command_zone));
        let _ = COMMAND_ZONE;
    }
}
