use std::cell::RefCell;

use crate::Session;

pub fn with_global<T>(work: impl FnOnce(&mut Session) -> T) -> T {
    thread_local! {
        static GLOBAL_SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
    }
    GLOBAL_SESSION.with(|global| {
        let mut guard = global.borrow_mut();
        let session = guard.get_or_insert_with(Session::new);
        work(session)
    })
}

// no test_usage necessary
