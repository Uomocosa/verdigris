use crate::Session;
use crate::online;

pub fn copy_link(session: &mut Session, now_ms: u64) {
    session.now_ms = now_ms;
    session.change_serial = session.change_serial.saturating_add(1);
    if let Some(code) = &session.code {
        session.pending_copy = Some(format!("{}/game/{code}", session.base));
        session.copy_failed = false;
        session.copy_until_ms = Some(now_ms.saturating_add(online::COPIED_LABEL_MS));
    }
}

// no test_usage necessary
