use gpui::{AnyElement, Context, Window};

use crate::BoardView;
use crate::cards;

pub fn motion_part(
    view: &mut BoardView,
    window: &Window,
    cx: &Context<BoardView>,
) -> Option<AnyElement> {
    if view.snapshot.priority_player.is_some() && !cx.reduce_motion() {
        BoardView::start_pulse_timer(view, cx);
    }
    if view.motion.is_empty() {
        return None;
    }
    if !cx.reduce_motion() {
        window.request_animation_frame();
    }
    let cache = cx
        .try_global::<cards::CardImageCache>()
        .cloned()
        .unwrap_or_else(cards::CardImageCache::offline);
    let elapsed_ms = view.motion_elapsed_ms();
    Some(BoardView::motion_child(
        view,
        elapsed_ms,
        window.scale_factor(),
        &cache,
        &cx.svg_renderer(),
    ))
}

// no test_usage necessary
