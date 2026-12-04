use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::cards;

pub fn element(view: &cards::PtBox) -> AnyElement {
    let width = view.width;
    let power_toughness = view.card.power_toughness();
    div()
        .absolute()
        .bottom(px(
            -width * (cards::PT_OVERHANG_RATIO + cards::FRAME_PADDING_RATIO)
        ))
        .right(px(0.0))
        .w(px(width * cards::PT_WIDTH_RATIO))
        .h(px(width * cards::PT_HEIGHT_RATIO))
        .rounded(px(width * cards::TEXT_RADIUS / cards::CARD_REFERENCE_WIDTH))
        .bg(rgb(cards::PARCHMENT_FLAT))
        .border(px(width * cards::RIM_WIDTH_RATIO))
        .border_color(rgb(cards::INK))
        .flex()
        .items_center()
        .justify_center()
        .font_family("Cinzel")
        .font_weight(FontWeight::BOLD)
        .text_size(px(width * cards::PT_TEXT_RATIO))
        .text_color(rgb(cards::PtBox::text_color(&view.card)))
        .child(
            power_toughness.map_or_else(String::new, |pt| format!("{}/{}", pt.power, pt.toughness)),
        )
        .into_any_element()
}

// no test_usage necessary
