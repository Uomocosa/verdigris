use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use magic_vocabulary::logic::event_args::EventArgs;
use magic_vocabulary::terms;

pub fn eval_linked_to<E: EventArgs>(
    answers: &rules::Rules,
    designation: terms::Designation,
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
                .and_then(|entity| entity.get::<cards::LinkedObjects>())
                .is_some_and(|held| held.linked(designation).contains(wanted))
        })
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::EXILED;
    use crate::cards;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::eval_linked_to;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS, WATCHWOLF]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        let mut held = cards::LinkedObjects::default();
        held.link(EXILED, *wolf);
        game.app.world_mut().entity_mut(*bears).insert(held);
        let event = TestRule {
            attacker: *wolf,
            player: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_linked_to(
                    &answers,
                    EXILED,
                    terms::ArgRef::Arg(TestRule::ATTACKER),
                    &event,
                    Some(*bears),
                ));
                assert!(!eval_linked_to(
                    &answers,
                    terms::Designation("test/other"),
                    terms::ArgRef::Arg(TestRule::ATTACKER),
                    &event,
                    Some(*bears),
                ));
                assert!(!eval_linked_to(
                    &answers,
                    EXILED,
                    terms::ArgRef::Arg(TestRule::ATTACKER),
                    &event,
                    Some(*wolf),
                ));
            })
            .unwrap();
        Ok(())
    }
}
