use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgba};

use crate::views;

pub fn online_label(text: &str) -> AnyElement {
    div()
        .h(px(15.0))
        .font_family("Inter")
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(12.0))
        .text_color(rgba(views::TEXT_SUBDUED))
        .child(text.to_owned())
        .into_any_element()
}

// no test_usage necessary
