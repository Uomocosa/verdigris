use crate::Session;
use crate::online;
use verdigris_server::ClientMessage;

pub fn create_game(session: &mut Session) {
    if session.code.is_some() || session.join_state == online::JoinState::Creating {
        return;
    }
    if !session.is_connected {
        session.connect = online::Connect::Yes;
    }
    session.change_serial = session.change_serial.saturating_add(1);
    session.join_state = online::JoinState::Creating;
    session.toast = None;
    session.outgoing.push_back(ClientMessage::CreateGame {
        format: session.format,
        deck: session.deck.clone(),
    });
}

// no test_usage necessary
