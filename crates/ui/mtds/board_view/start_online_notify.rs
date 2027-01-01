use gpui::Context;

use crate::{BoardView, Session};

pub fn start_online_notify(view: &BoardView, cx: &Context<BoardView>) {
    if !view.is_online() {
        return;
    }
    cx.spawn(async move |this, async_cx| {
        Session::with_global(|session| session.register_board(async_cx.clone(), this));
    })
    .detach();
}

// no test_usage necessary
