use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::layout;

pub fn at_rect(face: AnyElement, rect: layout::Rect) -> AnyElement {
    let placed = div().absolute().left(px(rect.x));
    placed.top(px(rect.y)).child(face).into_any_element()
}

// no test_usage necessary
