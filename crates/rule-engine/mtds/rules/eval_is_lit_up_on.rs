use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use magic_vocabulary::logic::event_args::EventArgs;
use magic_vocabulary::terms;

pub fn eval_is_lit_up_on<E: EventArgs>(
    answers: &rules::Rules,
    amount: terms::ArgId,
    reference: rules::ArgRef,
    event: &E,
) -> bool {
    let Some(result) = event
        .arg(amount)
        .or_else(|| answers.resolve_trigger_arg(amount, event))
        .and_then(|value| value.amount())
    else {
        return false;
    };
    let Some(others) = answers.resolve(reference, event) else {
        return false;
    };
    let entities: Vec<Entity> = match others {
        rules::ArgValue::Entity(found) => vec![found],
        rules::ArgValue::ObjectOrPlayer(found) => vec![found.entity()],
        rules::ArgValue::Entities(found) => found,
        rules::ArgValue::Player(_)
        | rules::ArgValue::Amount(_)
        | rules::ArgValue::Event(_)
        | rules::ArgValue::Counter(_) => return false,
    };
    entities.iter().any(|other| {
        answers.entities.get(*other).is_ok_and(|entity| {
            entity
                .get::<cards::CardDefinition>()
                .is_some_and(|definition| definition.lit_up.contains(&result))
        })
    })
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use super::eval_is_lit_up_on;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) =
            MockGame::new([P1.battlefield([INFORMATION_BOOTH, GRIZZLY_BEARS]), P2]);
        let [booth] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(INFORMATION_BOOTH)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let _ = game.app.world_mut().run_system_once(move |answers: rules::Rules| {
            let roll = |attraction: Entity, result: u32| events::RollToVisit {
                attraction,
                player: p1.id,
                result,
            };
            let on_attraction = rules::ArgRef::Arg(events::RollToVisit::ATTRACTION);
            assert!(eval_is_lit_up_on(
                &answers,
                events::RollToVisit::RESULT,
                on_attraction,
                &roll(*booth, 2)
            ));
            assert!(eval_is_lit_up_on(
                &answers,
                events::RollToVisit::RESULT,
                on_attraction,
                &roll(*booth, 6)
            ));
            assert!(!eval_is_lit_up_on(
                &answers,
                events::RollToVisit::RESULT,
                on_attraction,
                &roll(*booth, 4)
            ));
            assert!(!eval_is_lit_up_on(
                &answers,
                events::RollToVisit::RESULT,
                on_attraction,
                &roll(*bears, 2)
            ));
        });
        Ok(())
    }
}
