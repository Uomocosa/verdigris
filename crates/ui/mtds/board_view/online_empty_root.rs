use gpui::{Div, InteractiveElement, KeyDownEvent, ParentElement, Styled, Window, div, rgb};

use crate::constants::{MAT_EDGE, TEXT};
use crate::views;
use crate::{BoardLayout, BoardView};

pub fn online_empty_root(
    layout: &BoardLayout,
    width: f32,
    height: f32,
    escape: views::KeyDownHandler,
) -> Div {
    let mut root = div()
        .size_full()
        .relative()
        .bg(rgb(MAT_EDGE))
        .text_color(rgb(TEXT))
        .font_family("Inter")
        .child(BoardView::mat(layout));
    if let Some(overlay) = BoardView::online_overlay(width, height) {
        root = root.child(overlay);
    }
    root.capture_key_down(
        move |event: &KeyDownEvent, window: &mut Window, cx: &mut gpui::App| {
            escape(event, window, cx);
        },
    )
}

// no test_usage necessary
