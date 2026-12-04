use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::cards;

pub fn element(view: &cards::TextBox) -> AnyElement {
    let width = view.width;
    let lines: Vec<AnyElement> = view
        .lines
        .iter()
        .map(|line| {
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(width * 0.005))
                .children(view.line_elements(line))
                .into_any_element()
        })
        .collect();
    div()
        .w(px(width))
        .flex_1()
        .min_h(px(0.0))
        .p(px(width * cards::TEXT_PADDING_RATIO))
        .rounded(px(width * cards::TEXT_RADIUS / cards::CARD_REFERENCE_WIDTH))
        .bg(rgba(cards::TEXT_BOX_FILL))
        .font_family("Inter")
        .text_size(px(width * cards::RULES_TEXT_RATIO))
        .text_color(rgb(cards::INK))
        .gap(px(width * 0.008))
        .children(lines)
        .into_any_element()
}

// no test_usage necessary
