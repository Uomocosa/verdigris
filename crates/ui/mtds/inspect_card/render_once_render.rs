use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px, rgba};

use crate::cards;
use crate::views;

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
    let text_size = width * 11.0 / 760.0;
    let credit = artist.map(|artist| {
        div()
            .absolute()
            .left(px(width
                * (cards::FRAME_PADDING_RATIO
                    + cards::RIM_WIDTH_RATIO
                    + cards::TEXT_PADDING_RATIO)))
            .top(px(f32::mul_add(
                width,
                cards::FRAME_PADDING_RATIO
                    + cards::RIM_WIDTH_RATIO
                    + cards::NAME_BAR_HEIGHT_RATIO
                    + cards::ART_HEIGHT_RATIO,
                -text_size,
            )))
            .font_family("Inter")
            .text_size(px(text_size))
            .text_color(rgba(cards::INK | 0xb300_0000))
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
