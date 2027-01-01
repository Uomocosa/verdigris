use crate::Session;
use crate::online;
use verdigris_server::ClientMessage;

pub fn join_game(session: &mut Session, code: String) {
    session.change_serial = session.change_serial.saturating_add(1);
    if !session.is_connected || session.code.is_some() {
        return;
    }
    session.join_state = online::JoinState::Joining;
    session.toast = None;
    session.link_code = Some(code.clone());
    session.outgoing.push_back(ClientMessage::JoinGame { code, deck: None });
}

// no test_usage necessary
