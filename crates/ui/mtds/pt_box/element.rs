use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::cards;

pub fn element(view: &cards::PtBox) -> AnyElement {
    let width = view.width;
    let frame_inset = cards::FRAME_PADDING_RATIO + cards::RIM_WIDTH_RATIO;
    let power_toughness = view.card.power_toughness();
    div()
        .absolute()
        .bottom(px(width * (frame_inset + cards::PT_BOTTOM_INSET_RATIO)))
        .right(px(width * frame_inset))
        .w(px(width * cards::PT_WIDTH_RATIO))
        .h(px(width * cards::PT_HEIGHT_RATIO))
        .rounded(px(width * cards::PT_RADIUS_RATIO))
        .bg(rgb(cards::PARCHMENT_FROM))
        .border(px(width * cards::RIM_WIDTH_RATIO))
        .border_color(rgb(cards::FRAME_FILL))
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
