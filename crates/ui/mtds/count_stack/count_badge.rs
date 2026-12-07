use gpui::{AnyElement, IntoElement as _, ParentElement, Styled, div, px, rgb, rgba};

use crate::views::{COUNT_BADGE_SIZE, CountStack, GOLD_RIM, PLATE_BACKGROUND};

pub fn count_badge(stack: &CountStack) -> AnyElement {
    div()
        .absolute()
        .bottom(px(2.0))
        .right(px(2.0))
        .w(px(COUNT_BADGE_SIZE))
        .h(px(COUNT_BADGE_SIZE))
        .rounded(px(COUNT_BADGE_SIZE * 0.5))
        .bg(rgba(PLATE_BACKGROUND))
        .border_1()
        .border_color(rgba(GOLD_RIM))
        .flex()
        .items_center()
        .justify_center()
        .text_xs()
        .text_color(rgb(0x00ff_ffff))
        .child(format!("{}", stack.count))
        .into_any_element()
}

// no test_usage necessary
