use bevy::prelude::Entity;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

use crate::history;
use crate::rules;

pub fn matches_definition<E: Event>(
    recorded: &history::RecordedEvent,
    answers: &rules::Rules,
    provided: &terms::ProvidedEvent,
    outer: &E,
    viewpoint: Option<Entity>,
    subject: Entity,
    seq: u32,
) -> bool {
    let history = answers.history.single().ok();
    let arg_matches = |reference: terms::ArgRef| {
        let Some(viewpoint) = viewpoint else {
            return answers.resolve(reference, recorded).is_none();
        };
        let same_object = |recorded_entity: Entity| {
            history.as_ref().map_or_else(
                || recorded_entity == viewpoint,
                |history| {
                    history::RecordedEvent::objects_at_event(
                        answers,
                        history,
                        recorded.id,
                        seq,
                        recorded_entity,
                    )
                    .contains(&viewpoint)
                },
            )
        };
        match answers.resolve(reference, recorded) {
            Some(logic::ArgValue::Entity(entity)) => same_object(entity),
            Some(logic::ArgValue::Entities(entities)) => entities.iter().any(|e| same_object(*e)),
            Some(logic::ArgValue::ObjectOrPlayer(found)) => same_object(found.entity()),
            Some(logic::ArgValue::Player(player)) => same_object(*player),
            _ => false,
        }
    };
    if provided.at.is_some_and(|at| !arg_matches(at)) {
        return false;
    }
    answers.eval(&provided.subject, outer, Some(subject))
        && answers.eval(&provided.definition, recorded, Some(subject))
}

// no test_usage necessary
