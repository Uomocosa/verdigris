use bevy::prelude::Entity;

use crate::Attempt;
use crate::events;
use crate::rules;
use crate::zones;

pub fn to_exile(
    announcer: &mut zones::MoveAnnouncer,
    object: Entity,
    cause: rules::EventId,
    then: Option<Box<magic_vocabulary::logic::Effect>>,
) {
    let Ok(in_zone) = announcer.in_zones.get(object) else {
        bevy::log::trace!(target: "verdigris::406.1", announced = false, reason = "no in-zone", ?object, "to exile");
        return;
    };
    let Some(exile) = announcer.zones.find(zones::ZoneName::Exile, None) else {
        bevy::log::trace!(target: "verdigris::406.1", announced = false, reason = "no exile zone", ?object, "to exile");
        return;
    };
    bevy::log::trace!(
        target: "verdigris::406.1",
        announced = true,
        ?object,
        from = ?**in_zone,
        to = ?exile,
        "to exile"
    );
    announcer.moves.write(Attempt(events::MoveToZone {
        exiled_by: None,
        object,
        from: Some(**in_zone),
        to: exile,
        cause,
        counters: Vec::new(),
        is_entering_tapped: false,
        enters_face: None,
        library_position: None,
        then,
    }));
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, MessageReader};

    use crate::Attempt;
    use crate::EXILE;
    use crate::HAND;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use crate::zones::MoveAnnouncer;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let object: Entity = *bears;
        let exile: Entity = game.zone_entity(p1, EXILE).unwrap();
        let cause = rules::EventId("702.88a/rebound");
        game.app
            .world_mut()
            .run_system_once(move |mut announcer: MoveAnnouncer| {
                announcer.to_exile(object, cause, None);
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut moves: MessageReader<Attempt<events::MoveToZone>>| {
                    let announced: Vec<_> = moves.read().collect();
                    assert_eq!(announced.len(), 1);
                    assert_eq!(announced[0].object, object);
                    assert_eq!(announced[0].to, exile);
                },
            )
            .unwrap();
        Ok(())
    }
}
