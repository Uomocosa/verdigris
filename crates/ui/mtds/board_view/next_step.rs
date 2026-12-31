use gpui::Context;

use crate::BoardView;

pub fn next_step(view: &mut BoardView, cx: &mut Context<BoardView>) {
    view.game.set_auto_pass(0, true);
    view.refresh_from_source();
    view.pass_priority(cx);
    view.refresh_from_source();
    cx.notify();
}

// no test_usage necessary
