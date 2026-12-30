use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::layout;

pub fn at_centre(
    face: AnyElement,
    rect: layout::Rect,
    rotated_width: f32,
    rotated_height: f32,
) -> AnyElement {
    div()
        .absolute()
        .left(px((rotated_width - rect.width) * 0.5))
        .top(px((rotated_height - rect.height) * 0.5))
        .child(face)
        .into_any_element()
}

// no test_usage necessary
