use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::constants;
use crate::views;

pub fn online_pill(text: &str, width: f32, x: f32, y: f32) -> AnyElement {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(width))
        .h(px(44.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(22.0))
        .bg(rgba(views::PANEL_BACKGROUND))
        .border(px(1.5))
        .border_color(rgba(views::GOLD_RIM))
        .px(px(20.0))
        .font_family("Inter")
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(15.0))
        .text_color(rgb(constants::CHOICE_TEXT))
        .child(text.to_owned())
        .into_any_element()
}

// no test_usage necessary
