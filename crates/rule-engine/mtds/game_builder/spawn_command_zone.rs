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
    assert!(
        setup.commanders.len() <= 2,
        "MockGame: {} commanders designated for one player: 702.124g \"no partner \
         ability or combination of partner abilities can ever let a player have \
         more than two commanders\"",
        setup.commanders.len()
    );
    if let [first, second] = setup.commanders.as_slice() {
        assert!(
            testing::GameBuilder::is_legal_commander_pair(first, second),
            "MockGame: {} and {} cannot both be that player's commanders: neither \
             partner (702.124h), partner with (702.124i), friends forever (702.124j), \
             choose a Background (702.124k) nor Doctor's companion (702.124m) allows \
             this pair",
            first.front().name.as_str(),
            second.front().name.as_str()
        );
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
        let agenda = definition
            .secretly_chosen_names()
            .filter(|names| names.when_put_into == Some(zones::ZoneName::Command));
        let Some(agenda) = agenda else {
            bevy::log::trace!(
                target: "verdigris::905.4",
                names = ?definition.names(),
                "702.106a: no hidden agenda was written on this card, so it is not turned face down and no name is chosen"
            );
            let _ = app.world_mut().spawn((
                definition,
                zones::InZone(command_zone),
                cards::Owner(player),
            ));
            continue;
        };
        let keep = usize::try_from(agenda.count).unwrap_or(usize::MAX);
        let chosen_names: Vec<cards::CardName> = chosen_names.into_iter().take(keep).collect();
        if agenda.face_down {
            let mut designations = cards::Designations::default();
            designations.insert(FACE_DOWN_CONSPIRACY);
            let _ = app.world_mut().spawn((
                definition,
                zones::InZone(command_zone),
                cards::Owner(player),
                cards::HiddenAgendaNames(chosen_names),
                designations,
            ));
        } else {
            let _ = app.world_mut().spawn((
                definition,
                zones::InZone(command_zone),
                cards::Owner(player),
                cards::HiddenAgendaNames(chosen_names),
            ));
        }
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
