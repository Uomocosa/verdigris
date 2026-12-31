use crate::Session;
use gpui::Context;

use crate::BoardView;

pub fn next_step(view: &mut BoardView, cx: &mut Context<BoardView>) {
    if view.is_online() {
        Session::with_global(|session| {
            session.queue_set_auto_pass(true);
        });
        view.pass_priority(cx);
        return;
    }
    view.game.set_auto_pass(0, true);
    view.refresh_from_source();
    view.pass_priority(cx);
    view.refresh_from_source();
    cx.notify();
}

// no test_usage necessary
