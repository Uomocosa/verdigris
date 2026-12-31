use gpui::Context;
use verdigris_rule_engine::actions;

use crate::BoardView;

pub fn refresh(
    view: &mut BoardView,
    rejected: Option<actions::Rejected>,
    cx: &mut Context<BoardView>,
) {
    let next_toast = rejected.map(|rejection| format!("{rejection:?}"));
    let next_snapshot = view.engine.snapshot(0);
    let changed = next_snapshot != view.snapshot || next_toast != view.toast;
    if next_snapshot != view.snapshot {
        view.advance_motion(&next_snapshot);
    }
    view.snapshot = next_snapshot;
    view.toast = next_toast;
    if changed {
        cx.notify();
    }
}

// no test_usage necessary
