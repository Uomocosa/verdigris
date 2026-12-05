use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px, rgba};

use crate::cards;
use crate::views;

const CREDIT_INK: u32 = 0x1a1a_1ab3;

pub fn render_once_render(
    view: cards::InspectCard,
    _window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    cx.default_global::<cards::CardImageCache>();
    let cache = cx.global::<cards::CardImageCache>().clone();
    let cards::InspectCard { card, width } = view;
    let name = card.name().to_owned();
    let artist = cache.artist(&name);
    let text_size = width * 11.0 / 300.0;
    let credit = artist.map(|artist| {
        div()
            .absolute()
            .left(px(width
                * (cards::FRAME_PADDING_RATIO
                    + cards::RIM_WIDTH_RATIO
                    + cards::TEXT_PADDING_RATIO)))
            .right(px(width
                * (cards::PT_WIDTH_RATIO
                    + cards::FRAME_PADDING_RATIO
                    + cards::RIM_WIDTH_RATIO
                    + cards::TEXT_PADDING_RATIO)))
            .bottom(px(width
                * (cards::PT_BOTTOM_INSET_RATIO
                    + cards::FRAME_PADDING_RATIO
                    + cards::RIM_WIDTH_RATIO)))
            .font_family("Inter")
            .text_size(px(text_size))
            .text_color(rgba(CREDIT_INK))
            .child(format!("Illus. {artist}"))
            .into_any_element()
    });
    div()
        .relative()
        .rounded(px(12.0))
        .border_2()
        .border_color(rgba(views::SELECTED_GLOW))
        .child(cards::HandCard {
            mana_symbols: card.mana_cost(),
            card,
            width,
            on_click: None,
        })
        .children(credit)
        .into_any_element()
}

// no test_usage necessary
