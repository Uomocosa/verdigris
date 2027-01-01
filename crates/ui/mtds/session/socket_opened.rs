use crate::Session;
use crate::online::{Connect, JoinState};
use verdigris_server::ClientMessage;

pub fn socket_opened(session: &mut Session, now_ms: u64) {
    session.now_ms = now_ms;
    session.change_serial = session.change_serial.saturating_add(1);
    session.is_connected = true;
    session.connect = Connect::No;
    session.retry_at_ms = None;
    session.retry_step = 0;
    if let (Some(code), Some(seat), Some(token)) =
        (session.code.clone(), session.seat, session.token.clone())
    {
        session.join_state = JoinState::Rejoining;
        session.outgoing.push_back(ClientMessage::Rejoin { code, seat, token });
    } else if let Some(code) = session.link_code.clone() {
        session.join_state = JoinState::Joining;
        session.outgoing.push_back(ClientMessage::JoinGame { code, deck: None });
    }
}

// no test_usage necessary
