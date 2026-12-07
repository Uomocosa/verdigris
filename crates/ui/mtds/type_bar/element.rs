use gpui::{
    AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, linear_color_stop,
    linear_gradient, px, rgb,
};

use crate::cards;

pub fn element(bar: cards::TypeBar) -> AnyElement {
    let width = bar.width;
    let height = width * cards::TYPE_BAR_HEIGHT_RATIO;
    div()
        .w(px(width))
        .h(px(height))
        .rounded(px(height * 0.5))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(rgb(cards::PARCHMENT_FROM), 0.0),
            linear_color_stop(rgb(cards::PARCHMENT_TO), 1.0),
        ))
        .border(px(width * cards::RIM_WIDTH_RATIO))
        .border_color(rgb(bar.tint))
        .flex()
        .items_center()
        .px(px(width * 0.04))
        .overflow_hidden()
        .font_family("Cinzel")
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(width * cards::TYPE_TEXT_RATIO))
        .text_color(rgb(cards::INK))
        .child(bar.text)
        .into_any_element()
}

// no test_usage necessary
