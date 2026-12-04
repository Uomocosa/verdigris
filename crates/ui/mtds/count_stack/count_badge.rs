use gpui::{AnyElement, IntoElement as _, ParentElement, Styled, div, px, rgb};

use crate::views::{CountStack, LIFE_BADGE_BACKGROUND};

pub fn count_badge(stack: &CountStack) -> AnyElement {
    div()
        .absolute()
        .bottom(px(2.0))
        .right(px(2.0))
        .rounded(px(4.0))
        .bg(rgb(LIFE_BADGE_BACKGROUND))
        .px(px(4.0))
        .text_xs()
        .child(format!("{}", stack.count))
        .into_any_element()
}

// no test_usage necessary
