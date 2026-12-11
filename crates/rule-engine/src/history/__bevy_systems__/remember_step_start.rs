use bevy::prelude::MessageReader;
use bevy::prelude::Query;
use bevy::prelude::Res;

use crate::history;
use crate::turns;

pub fn remember_step_start(
    mut started: MessageReader<turns::StepStarted>,
    mut histories: Query<&mut history::GameHistory>,
    state: Res<turns::TurnState>,
) {
    let state = state.into_inner();
    let Ok(mut history) = histories.single_mut() else {
        return;
    };
    let seq = history.next_seq;
    for turns::StepStarted(step) in started.read() {
        history.step_starts.push(history::StepStart {
            step: *step,
            active: state.turn.active,
            turn: state.turn.number,
            seq,
        });
    }
}
