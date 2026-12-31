use verdigris_server::View;

use crate::Session;

pub fn board_view(session: &Session) -> Option<View> {
    let view = session.view.as_ref()?;
    Some(Session::rotated_view(view, session.seat.unwrap_or(0)))
}

// no test_usage necessary
