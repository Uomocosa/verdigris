use gpui::{AnyElement, Context, Window};

use crate::views;
use crate::{BoardLayout, BoardView};

pub fn end_overlays(
    view: &mut BoardView,
    layout: &BoardLayout,
    window: &Window,
    cx: &Context<BoardView>,
    about: &views::AboutHandlers,
    first_run: &views::FirstRunHandlers,
) -> Vec<AnyElement> {
    let mut elements: Vec<AnyElement> = Vec::new();
    if let Some(inspected) = view.hovered_card() {
        elements.push(BoardView::inspect_overlay(&inspected, layout, &view.view));
    }
    if let Some(motion_child) = BoardView::motion_part(view, window, cx) {
        elements.push(motion_child);
    }
    if let Some(overlay) = BoardView::win_overlay(&view.view, view.is_online()) {
        elements.push(overlay);
    }
    if let Some(overlay) = view.about_overlay(cx, about) {
        elements.push(overlay);
    }
    if let Some(overlay) = view.first_run_overlay(first_run) {
        elements.push(overlay);
    }
    elements
}

// no test_usage necessary
