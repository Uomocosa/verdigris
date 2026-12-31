use crate::Session;
use verdigris_server::{GameFormat, MagicMatch};

use crate::StoredSeat;
use crate::online::{Connect, JoinState};

pub fn start(
    session: &mut Session,
    base: String,
    link_code: Option<String>,
    stored: Option<&StoredSeat>,
    now_ms: u64,
) {
    *session = Session::new();
    session.base = base;
    session.now_ms = now_ms;
    session.decks = MagicMatch::ready_deck_names(GameFormat::OneVsOne);
    session.deck = session.decks.first().cloned();
    session.connect = Connect::Yes;
    if let (Some(code), Some(stored_seat)) = (&link_code, &stored)
        && stored_seat.code == *code
    {
        session.code = Some(stored_seat.code.clone());
        session.seat = Some(stored_seat.seat);
        session.token = Some(stored_seat.token.clone());
        session.join_state = JoinState::Rejoining;
    }
    session.link_code = link_code;
}

// no test_usage necessary
