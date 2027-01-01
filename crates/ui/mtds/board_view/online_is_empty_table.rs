use crate::BoardView;
use crate::Session;
use crate::online;

pub fn online_is_empty_table(view: &BoardView) -> bool {
    view.is_online()
        && Session::with_global(|session| {
            matches!(
                session.screen,
                online::Screen::Start | online::Screen::Waiting
            ) || (session.screen == online::Screen::Closed && session.view.is_none())
        })
}

// no test_usage necessary
