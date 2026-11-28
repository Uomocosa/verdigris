use bevy::prelude::MessageReader;
use bevy::prelude::ParamSet;
use bevy::prelude::Query;
use vocabulary::rules::traits::event::Event;

use crate::Did;
use crate::history;
use crate::rules;

pub fn record_did<E: Event>(
    mut did: MessageReader<Did<E>>,
    mut sets: ParamSet<(rules::Rules, Query<&mut history::GameHistory>)>,
) {
    let answers = sets.p0();
    let turn = answers.state.single().map_or(0, |state| state.turn.number);
    let mut histories = sets.p1();
    let Ok(mut history) = histories.single_mut() else {
        return;
    };
    for message in did.read() {
        let mut argued: Vec<(rules::ArgId, rules::ArgValue)> = Vec::new();
        for id in E::args() {
            if let Some(value) = message.arg(*id) {
                argued.push((*id, value));
            }
        }
        history.record(turn, E::ID, &argued);
    }
}
