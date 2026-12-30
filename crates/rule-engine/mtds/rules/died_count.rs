use bevy::prelude::Entity;
use frogmyr::Value;
use magic_vocabulary::logic::event::Event;

use crate::events;
use crate::history;
use crate::rules;

pub fn died_count<E: Event>(
    answers: &rules::Rules,
    history: &history::GameHistory,
    subject: &magic_vocabulary::logic::Filter,
    event: &E,
    current: u32,
    window_start: u32,
    spans_turns: bool,
    before: u32,
) -> i32 {
    let mut deaths = 0i32;
    for row in &history.happened_rows {
        if row.seq < window_start
            || row.seq >= before
            || (!spans_turns && row.turn != current)
            || row.event != *events::MoveToZone::ID
            || row.arg != *events::MoveToZone::OBJECT
        {
            continue;
        }
        #[rustfmt::skip]
        let Value::Entity(bits) = row.value else { continue; };
        #[rustfmt::skip]
        let from_battlefield = history.was_rows.iter().any(|was| was.seq == row.seq && was.entity == bits && was.characteristic == "Zone" && was.value == Value::Sym("Battlefield"));
        if !from_battlefield {
            continue;
        }
        if answers.eval_for_trigger(subject, event, Some(Entity::from_bits(bits))) {
            deaths = deaths.saturating_add(1);
        }
    }
    deaths
}

// no test_usage necessary
