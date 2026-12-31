use crate::Session;

pub const fn copy_failed(session: &mut Session) {
    session.copy_failed = true;
    session.copy_until_ms = None;
}

// no test_usage necessary
