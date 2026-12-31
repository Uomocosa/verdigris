use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::BoardLayout;
use crate::constants;
use crate::layout;

pub fn stack_label(layout: &BoardLayout, first: layout::Rect) -> AnyElement {
    let scale = layout.scale;
    div()
        .absolute()
        .left(px(first.x))
        .top(px(24.0f32.mul_add(-scale, first.y)))
        .w(px(first.width))
        .flex()
        .justify_end()
        .font_family("Inter")
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(12.0 * scale))
        .text_color(rgb(constants::BRASS))
        .child("Stack")
        .into_any_element()
}

// no test_usage necessary
