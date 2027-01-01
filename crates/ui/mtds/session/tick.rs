use crate::Session;
use crate::online;

pub fn tick(session: &mut Session, now_ms: u64) {
    session.now_ms = now_ms;
    if !session.is_connected && session.retry_at_ms.is_some_and(|retry_at| now_ms >= retry_at) {
        session.retry_at_ms = None;
        session.connect = online::Connect::Yes;
        session.change_serial = session.change_serial.saturating_add(1);
    }
}

// no test_usage necessary
