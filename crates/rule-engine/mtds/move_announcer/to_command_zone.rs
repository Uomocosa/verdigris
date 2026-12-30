use bevy::prelude::Entity;

use crate::Attempt;
use crate::events;
use crate::rules;
use crate::zones;

pub fn to_command_zone(
    announcer: &mut zones::MoveAnnouncer,
    object: Entity,
    cause: rules::EventId,
) {
    let Ok(in_zone) = announcer.in_zones.get(object) else {
        bevy::log::trace!(target: "verdigris::903.9a", announced = false, reason = "no in-zone", ?object, "to command zone");
        return;
    };
    let Ok(owner) = announcer.owners.get(object) else {
        bevy::log::trace!(target: "verdigris::903.9a", announced = false, reason = "no owner", ?object, "to command zone");
        return;
    };
    let Some(command_zone) = announcer.zones.find(zones::ZoneName::Command, Some(**owner)) else {
        bevy::log::trace!(target: "verdigris::903.9a", announced = false, reason = "no owner command zone", ?object, "to command zone");
        return;
    };
    bevy::log::trace!(
        target: "verdigris::903.9a",
        announced = true,
        ?object,
        from = ?**in_zone,
        to = ?command_zone,
        "to command zone"
    );
    announcer.moves.write(Attempt(events::MoveToZone {
        exiled_by: None,
        object,
        from: Some(**in_zone),
        to: command_zone,
        cause,
        counters: Vec::new(),
        is_entering_tapped: false,
        enters_face: None,
        library_position: None,
        then: None,
    }));
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, MessageReader};

    use crate::Attempt;
    use crate::COMMAND_ZONE;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use crate::zones;

    use super::to_command_zone;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.commanders([GRIZZLY_BEARS]), P2]);
        let [commander] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        let object: Entity = *commander;
        let command_zone: Entity = game.zone_entity(p1, COMMAND_ZONE).unwrap();
        let cause = rules::EventId("903.9a/commander-return");
        let _ = game.app.world_mut().run_system_once(move |mut announcer: zones::MoveAnnouncer| {
            to_command_zone(&mut announcer, object, cause);
        });
        let _ = game.app.world_mut().run_system_once(
            move |mut moves: MessageReader<Attempt<events::MoveToZone>>| {
                let announced: Vec<_> = moves.read().collect();
                assert_eq!(announced.len(), 1);
                assert_eq!(announced[0].object, object);
                assert_eq!(announced[0].cause, cause);
                assert_eq!(announced[0].to, command_zone);
            },
        );
        Ok(())
    }
}
