use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use magic_vocabulary::logic::event_args::EventArgs;
use magic_vocabulary::terms;

pub fn eval_same_name_as<E: EventArgs>(
    answers: &rules::Rules,
    reference: rules::ArgRef,
    event: &E,
    viewpoint: Option<Entity>,
) -> bool {
    let printed_name = |subject: Entity| -> Option<terms::CardName> {
        let entity = answers.entities.get(subject).ok()?;
        if entity.get::<cards::FaceDown>().is_some() {
            return None;
        }
        entity.get::<cards::CardDefinition>().map(|definition| definition.name.clone())
    };
    let Some(subject) = viewpoint else {
        return false;
    };
    let Some(name) = printed_name(subject) else {
        return false;
    };
    let others: Vec<Entity> = match answers.resolve(reference, event) {
        Some(rules::ArgValue::Entity(found)) => vec![found],
        Some(rules::ArgValue::ObjectOrPlayer(found)) => vec![found.entity()],
        Some(rules::ArgValue::Entities(found)) => found,
        Some(
            rules::ArgValue::Player(_)
            | rules::ArgValue::Amount(_)
            | rules::ArgValue::Event(_)
            | rules::ArgValue::Counter(_),
        )
        | None => return false,
    };
    others.iter().any(|other| printed_name(*other).is_some_and(|found| found == name))
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::testing::*;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use super::eval_same_name_as;
    use crate::events;
    use crate::rules;
    use magic_vocabulary::terms;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS, MURDER]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MURDER)?;
        let _ = game.app.world_mut().run_system_once(move |answers: rules::Rules| {
            let context = events::AbilityContext {
                spell_or_ability: Entity::from(bears),
            };
            assert!(eval_same_name_as(
                &answers,
                terms::ArgRef::Entity(Entity::from(bears)),
                &context,
                Some(Entity::from(bears))
            ));
            assert!(!eval_same_name_as(
                &answers,
                terms::ArgRef::Entity(Entity::from(murder)),
                &context,
                Some(Entity::from(bears))
            ));
            assert!(!eval_same_name_as(
                &answers,
                terms::ArgRef::Entity(Entity::from(bears)),
                &context,
                None
            ));
        });
        Ok(())
    }
}
