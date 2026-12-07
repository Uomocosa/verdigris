use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::cards;

pub fn element(view: &cards::PtBox) -> AnyElement {
    let power_toughness = view.card.power_toughness();
    div()
        .absolute()
        .bottom(px(view.bottom_inset))
        .right(px(view.right_inset))
        .w(px(view.width))
        .h(px(view.height))
        .rounded(px(view.corner_radius))
        .bg(rgb(cards::PARCHMENT_FROM))
        .border(px(view.border_width))
        .border_color(rgb(cards::FRAME_FILL))
        .flex()
        .items_center()
        .justify_center()
        .font_family("Inter")
        .font_weight(FontWeight::BOLD)
        .text_size(px(view.text_size))
        .text_color(rgb(cards::PtBox::text_color(&view.card)))
        .child(
            power_toughness.map_or_else(String::new, |pt| format!("{}/{}", pt.power, pt.toughness)),
        )
        .into_any_element()
}

// no test_usage necessary
