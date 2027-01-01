use crate::Session;
use verdigris_server::ClientMessage;

use crate::online::{Connect, JoinState, Screen, StoredSeatAction};

pub fn back(session: &mut Session) {
    session.change_serial = session.change_serial.saturating_add(1);
    match session.screen {
        Screen::Waiting => {
            if session.is_connected {
                session.outgoing.push_back(ClientMessage::LeaveGame);
            }
        }
        Screen::Closed => {}
        Screen::Start | Screen::Board => return,
    }
    session.code = None;
    session.seat = None;
    session.token = None;
    session.view = None;
    session.closed_text = None;
    session.toast = None;
    session.link_code = None;
    session.join_state = JoinState::None;
    session.retry_at_ms = None;
    session.stored_action = StoredSeatAction::Forget;
    session.screen = Screen::Start;
    session.connect = Connect::Reconnect;
}

// no test_usage necessary
