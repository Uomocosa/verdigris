use gpui::{AnyElement, FontWeight, IntoElement as _, ParentElement, Styled, div, px, rgb, rgba};

use crate::constants;
use crate::views::{BADGE_BACKGROUND, CREAM_TEXT, CountStack};

const PILE_DESIGN_HEIGHT: f32 = 90.0;

pub fn count_badge(stack: &CountStack) -> AnyElement {
    let unit = stack.card_height / PILE_DESIGN_HEIGHT;
    div()
        .absolute()
        .left(px(18.0 * unit))
        .top(px(76.0 * unit))
        .h(px(20.0 * unit))
        .rounded(px(5.0 * unit))
        .bg(rgba(BADGE_BACKGROUND))
        .border(px(unit))
        .border_color(rgb(constants::BRASS))
        .px(px(6.0 * unit))
        .flex()
        .items_center()
        .font_family("Inter")
        .font_weight(FontWeight::BOLD)
        .text_size(px(12.0 * unit))
        .text_color(rgb(CREAM_TEXT))
        .child(format!("{}", stack.count))
        .into_any_element()
}

// no test_usage necessary
