use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::views;

pub fn online_heading(text: &str) -> AnyElement {
    div()
        .h(px(28.0))
        .font_family("Alegreya")
        .font_weight(FontWeight::EXTRA_BOLD)
        .text_size(px(24.0))
        .text_color(rgb(views::CREAM_TEXT))
        .child(text.to_owned())
        .into_any_element()
}

// no test_usage necessary
