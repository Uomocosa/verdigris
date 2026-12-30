use bevy::prelude::Entity;
use magic_vocabulary::logic::event::Event;

use crate::events;
use crate::history;
use crate::players;
use crate::rules;

pub fn snapshot_subject(
    answers: &rules::Rules,
    provided: &magic_vocabulary::terms::ProvidedEvent,
    history: &history::GameHistory,
    event_id: magic_vocabulary::terms::EventId,
    seq: u32,
    subject: Entity,
    you: Option<players::PlayerId>,
    spell: Option<Entity>,
) -> magic_vocabulary::terms::ProvidedEvent {
    let mut rewritten = provided.clone();
    if *event_id != *events::DealDamage::ID {
        return rewritten;
    }
    let rows: Vec<&history::WasRow> = history
        .was_rows
        .iter()
        .filter(|row| row.seq == seq && row.entity == subject.to_bits())
        .collect();
    bevy::log::trace!(
        target: "verdigris::702.76a",
        ?seq,
        ?subject,
        rows = rows.len(),
        "snapshot subject for happened"
    );
    rewritten.subject = magic_vocabulary::logic::Filter::from(answers.rewrite_snapshot(
        &provided.subject,
        &rows,
        you,
        seq,
        subject,
        spell,
    ));
    rewritten.definition = answers.expand_defines_and_cause(&provided.definition, history, seq);
    rewritten
}

// no test_usage necessary
