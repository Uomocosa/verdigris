use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use magic_vocabulary::logic::event_args::EventArgs;

pub fn eval_chosen_name_of<E: EventArgs>(
    answers: &rules::Rules,
    reference: rules::ArgRef,
    event: &E,
    viewpoint: Option<Entity>,
) -> bool {
    let Some(subject) = viewpoint else {
        return false;
    };
    let sources: Vec<Entity> = match answers.resolve(reference, event) {
        Some(rules::ArgValue::Entity(found)) => vec![found],
        Some(rules::ArgValue::ObjectOrPlayer(found)) => vec![found.entity()],
        Some(rules::ArgValue::Player(player)) => vec![*player],
        Some(rules::ArgValue::Entities(found)) => found,
        Some(
            rules::ArgValue::Amount(_) | rules::ArgValue::Event(_) | rules::ArgValue::Counter(_),
        )
        | None => return false,
    };
    let Ok(entity) = answers.entities.get(subject) else {
        return false;
    };
    if entity.get::<cards::FaceDown>().is_some() {
        return false;
    }
    let Some(definition) = entity.get::<cards::CardDefinition>() else {
        return false;
    };
    sources.iter().any(|source| {
        answers
            .entities
            .get(*source)
            .ok()
            .and_then(|found| found.get::<cards::HiddenAgendaNames>())
            .is_some_and(|chosen| chosen.iter().any(|name| *name == definition.name))
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::eval_chosen_name_of;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS, MURDER]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let bears: Entity = *bears;
        let _ = game.app.world_mut().run_system_once(move |answers: rules::Rules| {
            let event = events::AbilityContext {
                spell_or_ability: bears,
            };
            assert!(!eval_chosen_name_of(
                &answers,
                terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY),
                &event,
                Some(bears)
            ));
        });
        Ok(())
    }
}
