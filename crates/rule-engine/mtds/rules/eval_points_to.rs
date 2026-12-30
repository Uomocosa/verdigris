use bevy::prelude::Entity;

use crate::rules;
use magic_vocabulary::logic::event_args::EventArgs;

pub fn eval_points_to<E: EventArgs>(
    answers: &rules::Rules,
    component: &rules::ComponentRef,
    reference: rules::ArgRef,
    event: &E,
    viewpoint: Option<Entity>,
) -> bool {
    let wanteds: Vec<Entity> = match answers.resolve(reference, event) {
        Some(rules::ArgValue::Entity(found)) => vec![found],
        Some(rules::ArgValue::ObjectOrPlayer(found)) => vec![found.entity()],
        Some(rules::ArgValue::Player(player)) => vec![*player],
        Some(rules::ArgValue::Entities(found)) => found,
        Some(
            rules::ArgValue::Amount(_) | rules::ArgValue::Event(_) | rules::ArgValue::Counter(_),
        )
        | None => return false,
    };
    viewpoint.is_some_and(|subject| {
        wanteds.iter().all(|wanted| {
            answers
                .entities
                .get(subject)
                .ok()
                .and_then(|entity| rules::ComponentTable::targets(component.id, &entity))
                .is_some_and(|found| found.contains(wanted))
        })
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::rules;
    use crate::testing::*;

    use super::eval_points_to;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let attack = TestRule {
            attacker: *bears,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_points_to(
                    &answers,
                    &rules::ComponentRef::relation::<cards::Owner>(),
                    TestRule::PLAYER.into(),
                    &attack,
                    Some(*bears),
                ));
            })
            .unwrap();
        Ok(())
    }
}
