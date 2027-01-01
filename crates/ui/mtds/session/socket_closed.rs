use crate::Session;
use crate::online;

pub fn socket_closed(session: &mut Session, now_ms: u64) {
    session.now_ms = now_ms;
    session.change_serial = session.change_serial.saturating_add(1);
    session.is_connected = false;
    session.connect = online::Connect::No;
    if session.code.is_some() && session.seat.is_some() {
        let delay = Session::retry_delay_ms(session.retry_step);
        session.retry_step = session.retry_step.saturating_add(1);
        session.retry_at_ms = Some(now_ms.saturating_add(delay));
    } else {
        session.retry_at_ms = None;
        session.outgoing.clear();
        if session.join_state == online::JoinState::Creating {
            session.join_state = online::JoinState::None;
        }
    }
}

// no test_usage necessary
