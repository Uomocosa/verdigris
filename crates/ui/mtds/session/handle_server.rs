use crate::Session;
use verdigris_server::ServerMessage;

use crate::StoredSeat;
use crate::online::{JoinState, Screen, StoredSeatAction};

pub fn handle_server(session: &mut Session, message: ServerMessage, now_ms: u64) {
    session.now_ms = now_ms;
    session.change_serial = session.change_serial.saturating_add(1);
    match message {
        ServerMessage::WaitingGames { games } => {
            let mut games = games;
            games.sort_by(|left, right| left.code.cmp(&right.code));
            session.waiting_games = games;
        }
        ServerMessage::Joined { code, seat, token } => {
            let was_creating = session.join_state == JoinState::Creating;
            session.join_state = JoinState::None;
            session.stored_action = StoredSeatAction::Store(StoredSeat {
                code: code.clone(),
                seat,
                token: token.clone(),
            });
            session.pending_address = Some(format!("/game/{code}"));
            session.code = Some(code);
            session.seat = Some(seat);
            session.token = Some(token);
            session.link_code = session.code.clone();
            session.retry_step = 0;
            session.retry_at_ms = None;
            session.toast = None;
            session.screen = if was_creating {
                Screen::Waiting
            } else {
                Screen::Board
            };
        }
        ServerMessage::WaitingForOtherPlayer => {
            session.screen = Screen::Waiting;
        }
        ServerMessage::View(view) => {
            session.view = Some(*view);
            session.screen = Screen::Board;
            session.toast = None;
            session.retry_step = 0;
        }
        ServerMessage::Refused { text } => {
            if matches!(
                session.join_state,
                JoinState::Joining | JoinState::Rejoining
            ) {
                session.join_state = JoinState::None;
                session.code = None;
                session.seat = None;
                session.token = None;
                session.link_code = None;
                session.stored_action = StoredSeatAction::Forget;
                session.screen = Screen::Start;
            } else if session.join_state == JoinState::Creating {
                session.join_state = JoinState::None;
            }
            session.toast = Some(text);
            session.toast_serial = session.toast_serial.saturating_add(1);
        }
        ServerMessage::Closed { text } => {
            session.screen = Screen::Closed;
            session.closed_text = Some(text);
            session.join_state = JoinState::None;
        }
    }
}

// no test_usage necessary
