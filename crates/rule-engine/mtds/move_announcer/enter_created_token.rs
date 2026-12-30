use bevy::prelude::{Commands, Entity};

use crate::Attempt;
use crate::BATTLEFIELD;
use crate::cards;
use crate::events;
use crate::zones;
use magic_vocabulary::logic::event::Event;

pub fn enter_created_token(
    announcer: &mut zones::MoveAnnouncer,
    commands: &mut Commands,
    token: Entity,
) -> zones::CreatedTokenEntering {
    let Ok(owner) = announcer.owners.get(token) else {
        return zones::CreatedTokenEntering::CouldNotEnter;
    };
    if announcer.in_zones.get(token).is_ok() {
        return zones::CreatedTokenEntering::AlreadyInZone;
    }
    if announcer.left_zones.get(token).is_ok() {
        bevy::log::trace!(
            target: "verdigris::701.7a",
            ?token,
            "111.1/701.7a: a created token that already entered and left (exiled in the same resolution that created it) is not put onto the battlefield again; its new object in the zone it moved to is left to 704.5d"
        );
        return zones::CreatedTokenEntering::AlreadyInZone;
    }
    let Some(battlefield) = announcer.zones.find(BATTLEFIELD, Some(**owner)) else {
        return zones::CreatedTokenEntering::CouldNotEnter;
    };
    let is_entering_tapped = announcer.enters_tapped.contains(token);
    bevy::log::trace!(target: "verdigris::701.7a", token = ?token, is_entering_tapped, "a created token is put onto the battlefield");
    announcer.moves.write(Attempt(events::MoveToZone {
        exiled_by: None,
        object: token,
        to: battlefield,
        from: None,
        cause: events::Create::ID,
        counters: Vec::new(),
        is_entering_tapped,
        enters_face: None,
        library_position: None,
        then: None,
    }));
    commands.entity(token).remove::<cards::EnteringTapped>();
    zones::CreatedTokenEntering::Entered
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Commands, Entity};

    use crate::BATTLEFIELD;
    use crate::testing::*;
    use crate::zones;

    use super::enter_created_token;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let bears: Entity = *bears;
        game.app
            .world_mut()
            .run_system_once(
                move |mut commands: Commands, mut announcer: zones::MoveAnnouncer| {
                    assert_eq!(
                        enter_created_token(&mut announcer, &mut commands, bears),
                        zones::CreatedTokenEntering::AlreadyInZone,
                        "a card already in a zone is not put onto the battlefield again"
                    );
                    assert_eq!(
                        enter_created_token(&mut announcer, &mut commands, Entity::PLACEHOLDER),
                        zones::CreatedTokenEntering::CouldNotEnter,
                        "an entity with no owner cannot enter"
                    );
                },
            )
            .unwrap();
        Ok(())
    }
}
