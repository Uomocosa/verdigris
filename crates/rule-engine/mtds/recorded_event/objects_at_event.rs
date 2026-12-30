use bevy::prelude::Entity;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

use crate::events;
use crate::history;
use crate::rules;
use crate::zones;

pub fn objects_at_event(
    answers: &rules::Rules,
    history: &history::GameHistory,
    event_id: terms::EventId,
    seq: u32,
    recorded: Entity,
) -> Vec<Entity> {
    let mut objects = vec![recorded];
    let successor = |entity: Entity| {
        answers
            .entities
            .get(entity)
            .ok()
            .and_then(|found| found.get::<zones::LeftZone>())
            .map(|left| **left)
    };
    let Some(became) = successor(recorded) else {
        return objects;
    };
    let is_own_move = |move_seq: u32| {
        if *event_id == *events::MoveToZone::ID {
            return move_seq == seq;
        }
        history.happened_rows.iter().any(|row| {
            row.seq == move_seq
                && row.event == *events::MoveToZone::ID
                && row.arg == *events::MoveToZone::CAUSE
                && row.value == frogmyr::Value::Sym(*event_id)
        })
    };
    let own_move = history
        .happened_rows
        .iter()
        .filter(|row| {
            row.seq >= seq
                && row.event == *events::MoveToZone::ID
                && row.arg == *events::MoveToZone::OBJECT
                && row.value == frogmyr::Value::Entity(recorded.to_bits())
        })
        .map(|row| row.seq)
        .find(|move_seq| is_own_move(*move_seq));
    let Some(move_seq) = own_move else {
        return objects;
    };
    objects.push(became);
    if let Some(stack_object) = successor(became) {
        let on_stack = answers
            .entities
            .get(stack_object)
            .ok()
            .and_then(|found| found.get::<zones::InZone>().copied())
            .and_then(|zone| answers.zones.get(*zone).ok())
            .is_some_and(|(_, zone, _)| *zone == zones::ZoneName::Stack);
        let was_cast = history.happened_rows.iter().any(|row| {
            row.seq > move_seq
                && row.event == *events::Cast::ID
                && row.arg == *events::Cast::SPELL
                && row.value == frogmyr::Value::Entity(stack_object.to_bits())
        });
        if on_stack || was_cast {
            objects.push(stack_object);
        }
    }
    objects
}

// no test_usage necessary
