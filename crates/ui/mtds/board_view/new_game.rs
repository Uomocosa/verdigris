use gpui::Context;

use crate::{BoardMotion, BoardView, EngineHost, View};

pub fn new_game(view: &mut BoardView, cx: &mut Context<BoardView>) {
    view.engine = EngineHost::new_two_player();
    let board = view.engine.snapshot(0);
    let next = View::from_snapshot(&board, 0, 0, Vec::new());
    view.clear_motion();
    view.view = next;
    view.toast = None;
    view.last_places = BoardMotion::placements(&view.view, &view.last_layout);
    cx.notify();
}

// no test_usage necessary
