use bevy::prelude::Entity;

use crate::Attempt;
use crate::events;
use crate::rules;
use crate::zones;

pub fn to_graveyard(announcer: &mut zones::MoveAnnouncer, object: Entity, cause: rules::EventId) {
    let Ok(in_zone) = announcer.in_zones.get(object) else {
        bevy::log::trace!(target: "verdigris::400.6", announced = false, reason = "no in-zone", ?object, "to graveyard");
        return;
    };
    let Ok(owner) = announcer.owners.get(object) else {
        bevy::log::trace!(target: "verdigris::400.6", announced = false, reason = "no owner", ?object, "to graveyard");
        return;
    };
    let Some(graveyard) = announcer.zones.find(zones::ZoneName::Graveyard, Some(**owner)) else {
        bevy::log::trace!(target: "verdigris::400.6", announced = false, reason = "no owner graveyard", ?object, "to graveyard");
        return;
    };
    bevy::log::trace!(
        target: "verdigris::400.6",
        announced = true,
        ?object,
        from = ?**in_zone,
        to = ?graveyard,
        "to graveyard"
    );
    announcer.moves.write(Attempt(events::MoveToZone {
        exiled_by: None,
        object,
        from: Some(**in_zone),
        to: graveyard,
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
    use crate::HAND;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use crate::zones;

    use super::to_graveyard;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let object: Entity = *bears;
        let cause = rules::EventId("701.9a/discard");
        game.app
            .world_mut()
            .run_system_once(move |mut announcer: zones::MoveAnnouncer| {
                to_graveyard(&mut announcer, object, cause);
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut moves: MessageReader<Attempt<events::MoveToZone>>| {
                    assert!(
                        moves.read().any(|move_| move_.object == object && move_.cause == cause)
                    );
                },
            )
            .unwrap();
        Ok(())
    }
}
