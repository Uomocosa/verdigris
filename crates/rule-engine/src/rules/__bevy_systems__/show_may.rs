use bevy::prelude::{MessageReader, MessageWriter, ResMut};

use crate::May;
use crate::actions;
use crate::players;
use crate::rules;
use magic_vocabulary::logic::event::Event;

pub fn show_may<E: Event>(
    mut asks: MessageReader<May<E>>,
    mut offered: MessageWriter<actions::Ask>,
    mut pending: ResMut<actions::PendingMayAsks<E>>,
    players: players::Players,
) {
    for ask in asks.read() {
        if players.is_still_in_the_game(ask.chooser) {
            for candidate in E::args().iter().filter_map(|id| match ask.event.arg(*id) {
                Some(rules::ArgValue::Entity(entity)) => Some(entity),
                Some(rules::ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
                _ => None,
            }) {
                offered.write(actions::Ask(actions::Choice::Pick(
                    actions::PickChoice::from_may(ask.chooser, candidate, None),
                )));
            }
            pending.push(ask.clone());
        }
    }
    pending.retain(|ask| players.is_still_in_the_game(ask.chooser));
}
