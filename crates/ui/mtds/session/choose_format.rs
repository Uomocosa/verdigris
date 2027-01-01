use verdigris_server::{GameFormat, MagicMatch};

use crate::Session;

pub fn choose_format(session: &mut Session, format: GameFormat) {
    session.format = format;
    session.decks = MagicMatch::ready_deck_names(format);
    session.deck = session.decks.first().cloned();
    session.change_serial = session.change_serial.saturating_add(1);
}

// no test_usage necessary
