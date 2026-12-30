use bevy::prelude::Entity;
use magic_vocabulary::logic::event::Event;

use crate::rules;

pub fn eval_event_is<E: Event>(
    answers: &rules::Rules,
    id: rules::EventId,
    holder: rules::ArgRef,
    event: &E,
    viewpoint: Option<Entity>,
) -> bool {
    let held_by = match answers.resolve(holder, event) {
        Some(rules::ArgValue::Entity(found)) => Some(found),
        Some(rules::ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
        Some(rules::ArgValue::Player(player)) => Some(*player),
        _ => None,
    };
    event.event_id() == id && viewpoint.is_some() && held_by == viewpoint
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use magic_vocabulary::logic::event::Event;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::eval_event_is;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let attack = events::Attack {
                    attacker: *bears,
                    player: p2.id,
                };
                let holder = events::Attack::HOLDER;
                assert!(eval_event_is(
                    &answers,
                    events::Attack::ID,
                    holder,
                    &attack,
                    Some(*bears)
                ));
                assert!(!eval_event_is(
                    &answers,
                    events::Attack::ID,
                    holder,
                    &attack,
                    None
                ));
                let other = events::DeclareAttackers::ID;
                assert!(!eval_event_is(
                    &answers,
                    other,
                    holder,
                    &attack,
                    Some(*bears)
                ));
            })
            .unwrap();
        Ok(())
    }
}
