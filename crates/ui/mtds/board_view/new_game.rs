use gpui::Context;

use crate::BoardMotion;
use crate::BoardView;
use crate::EngineHost;

pub fn new_game(view: &mut BoardView, cx: &mut Context<BoardView>) {
    view.engine = EngineHost::new_two_player();
    let snapshot = view.engine.snapshot(0);
    view.clear_motion();
    view.snapshot = snapshot;
    view.toast = None;
    view.last_places = BoardMotion::placements(&view.snapshot, &view.last_layout);
    cx.notify();
}

// no test_usage necessary
