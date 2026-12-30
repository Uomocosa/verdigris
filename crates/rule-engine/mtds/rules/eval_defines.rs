use bevy::prelude::Entity;
use magic_vocabulary::logic::event::Event;

use crate::rules;

pub fn eval_defines<E: Event>(
    answers: &rules::Rules,
    named: &magic_vocabulary::logic::DefinitionRef,
    event: &E,
    viewpoint: Option<Entity>,
) -> bool {
    let default: magic_vocabulary::logic::Definition = (*named.meaning).clone().into();
    if answers.eval(&named.meaning, event, viewpoint) {
        return true;
    }
    let its_events = default.events();
    let is_one_of_its_events =
        its_events.is_empty() || its_events.iter().any(|(id, _)| *id == E::ID);
    is_one_of_its_events && answers.waived(event, rules::Target::Definition(named.id), false, None)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::eval_defines;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let attack = events::Attack {
                    attacker: *bears,
                    player: p2.id,
                };
                let attack_definition = magic_vocabulary::ATTACK.named().unwrap();
                let attack_alone_definition = magic_vocabulary::ATTACK_ALONE.named().unwrap();
                assert!(eval_defines(
                    &answers,
                    &attack_definition,
                    &attack,
                    Some(*bears)
                ));
                assert!(!eval_defines(
                    &answers,
                    &attack_definition,
                    &attack,
                    Some(*p1.id)
                ));
                assert!(!eval_defines(
                    &answers,
                    &attack_alone_definition,
                    &attack,
                    Some(*bears)
                ));
            })
            .unwrap();
        Ok(())
    }
}
