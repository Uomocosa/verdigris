use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use magic_vocabulary::logic::event::Event;

pub fn consulted_entities<E: Event>(
    answers: &rules::Rules,
    event: &E,
) -> Vec<(rules::ArgRef, Entity)> {
    let mut visited: Vec<(rules::ArgRef, Entity)> = Vec::new();
    for id in E::args() {
        let mut candidates: Vec<(rules::ArgRef, Entity)> = Vec::new();
        if let Some(rules::ArgValue::Entities(elements)) = event.arg(*id) {
            for element in elements {
                candidates.push((rules::ArgRef::Arg(*id), element));
                if let Ok(found) = answers.entities.get(element) {
                    if let Some(controller) = found
                        .get::<cards::Controller>()
                        .map(|controller| ***controller)
                        .or_else(|| found.get::<cards::Owner>().map(|owner| ***owner))
                    {
                        candidates.push((rules::ArgRef::ControllerOf(*id), controller));
                    }
                    if let Some(owner) = found.get::<cards::Owner>().map(|owner| ***owner) {
                        candidates.push((rules::ArgRef::OwnerOf(*id), owner));
                    }
                }
            }
        } else {
            for reference in [
                rules::ArgRef::Arg(*id),
                rules::ArgRef::ControllerOf(*id),
                rules::ArgRef::OwnerOf(*id),
            ] {
                let Some(entity) =
                    answers.resolve(reference, event).and_then(|value| match value {
                        rules::ArgValue::Entity(entity) => Some(entity),
                        rules::ArgValue::ObjectOrPlayer(found) => Some(found.entity()),
                        rules::ArgValue::Player(player) => Some(*player),
                        rules::ArgValue::Entities(_)
                        | rules::ArgValue::Amount(_)
                        | rules::ArgValue::Event(_)
                        | rules::ArgValue::Counter(_) => None,
                    })
                else {
                    continue;
                };
                candidates.push((reference, entity));
            }
        }
        for (reference, entity) in candidates {
            if visited.contains(&(reference, entity)) {
                continue;
            }
            visited.push((reference, entity));
        }
    }
    visited
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;

    use super::consulted_entities;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) =
            MockGame::new([P1.battlefield([TEST_RULE_WAIVER, GRIZZLY_BEARS]), P2]);
        let [waiver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_RULE_WAIVER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let waived_event = TestRule {
                    attacker: *waiver,
                    player: p1.id,
                };
                let plain_event = TestRule {
                    attacker: *bears,
                    player: p1.id,
                };
                let consulted = consulted_entities(&answers, &waived_event);
                assert!(consulted.iter().any(|(_, entity)| *entity == *waiver));
                assert!(consulted.iter().any(|(_, entity)| *entity == *p1));
                let plain = consulted_entities(&answers, &plain_event);
                assert!(plain.iter().any(|(_, entity)| *entity == *bears));
                assert!(plain.iter().any(|(_, entity)| *entity == *p1));
            })
            .unwrap();
        Ok(())
    }
}
