use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::cards;

pub fn element(frame: cards::CardFrame) -> AnyElement {
    div()
        .relative()
        .w(px(frame.width))
        .h(px(frame.height))
        .rounded(px(frame.corner_radius))
        .bg(rgb(cards::FRAME_FILL))
        .shadow(frame.shadows)
        .border(px(frame.rim_width))
        .border_color(rgb(cards::CardFrame::frame_tint(&frame.colors)))
        .p(px(frame.padding))
        .flex()
        .flex_col()
        .children(frame.children)
        .into_any_element()
}

// no test_usage necessary
