use gpui::Context;
use verdigris_rule_engine::actions;

use crate::{BoardView, View};

pub fn refresh(
    view: &mut BoardView,
    rejected: Option<actions::Rejected>,
    cx: &mut Context<BoardView>,
) {
    let next_toast = rejected.map(|rejection| format!("{rejection:?}"));
    let board = view.engine.snapshot(0);
    let next_view = View::from_snapshot(&board, 0, 0, Vec::new());
    let changed = next_view != view.view || next_toast != view.toast;
    if next_view != view.view {
        view.advance_motion(&next_view);
    }
    view.view = next_view;
    view.toast = next_toast;
    if changed {
        cx.notify();
    }
}

// no test_usage necessary
