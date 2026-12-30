use bevy::prelude::Entity;
use frogmyr::Value;

use magic_vocabulary::logic::event::Event;

use crate::events;
use crate::history;
use crate::rules;

pub fn spell_cast_seq(
    _answers: &rules::Rules,
    history: &history::GameHistory,
    spell: Entity,
) -> Option<u32> {
    let bits = spell.to_bits();
    history
        .happened_rows
        .iter()
        .filter(|row| {
            row.event == *events::Cast::ID
                && row.arg == *events::Cast::SPELL
                && row.value == Value::Entity(bits)
        })
        .map(|row| row.seq)
        .min()
}

// no test_usage necessary
