use gpui::Context;

use crate::BoardView;

pub fn new_game(view: &mut BoardView, cx: &mut Context<BoardView>) {
    view.new_game_from_source();
    cx.notify();
}

// no test_usage necessary
