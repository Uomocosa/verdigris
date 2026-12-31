use crate::BoardView;
use crate::Session;
use crate::views;

pub fn publish_online_elements(view: &BoardView, clickables: &[views::Clickable]) {
    if !view.is_online() {
        return;
    }
    let board_snapshot = view.view.clone();
    Session::with_global(|session| {
        session.publish_clickables(clickables, &board_snapshot);
    });
}

// no test_usage necessary
