use bevy::prelude::{MessageReader, Query};

use crate::AnswerStore;
use crate::LEGEND;
use crate::StoredAnswer;
use crate::actions;

pub fn ingest_answered(
    mut answered: MessageReader<actions::Answered>,
    mut answers: Query<&mut AnswerStore>,
) {
    let Ok(store) = answers.single_mut() else {
        return;
    };
    let mut inner = store.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    for message in answered.read() {
        let actions::Choice::Pick(choice) = &message.choice else {
            continue;
        };
        if choice.id != LEGEND {
            continue;
        }
        let actions::Action::Choose(chosen) = &message.answer else {
            continue;
        };
        let Some(chosen) = chosen.first().copied() else {
            continue;
        };
        inner.push(StoredAnswer {
            player: choice.player,
            among: choice.fixed().into_iter().flatten().copied().collect(),
            chosen,
        });
    }
}
