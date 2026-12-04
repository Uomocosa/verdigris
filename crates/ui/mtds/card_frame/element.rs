use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::cards;
use crate::views;

pub fn element(frame: cards::CardFrame) -> AnyElement {
    div()
        .relative()
        .w(px(frame.width))
        .h(px(frame.width / views::CARD_ASPECT))
        .rounded(px(frame.width * cards::FRAME_CORNER_RATIO))
        .bg(rgb(cards::FRAME_FILL))
        .shadow(frame.shadows)
        .border(px(frame.width * cards::RIM_WIDTH_RATIO))
        .border_color(rgb(cards::CardFrame::frame_tint(&frame.colors)))
        .p(px(frame.width * cards::FRAME_PADDING_RATIO))
        .flex()
        .flex_col()
        .children(frame.children)
        .into_any_element()
}

// no test_usage necessary
