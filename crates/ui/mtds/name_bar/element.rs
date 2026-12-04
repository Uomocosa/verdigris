use gpui::{
    AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, linear_color_stop,
    linear_gradient, px, rgb,
};

use crate::cards;

pub fn element(bar: cards::NameBar) -> AnyElement {
    let width = bar.width;
    let icons: Vec<AnyElement> = bar
        .mana_symbols
        .into_iter()
        .map(|symbol| {
            cards::ManaSymbolIcon {
                symbol,
                diameter: width * cards::MANA_ICON_RATIO,
            }
            .element()
        })
        .collect();
    div()
        .w(px(width))
        .h(px(width * cards::NAME_BAR_HEIGHT_RATIO))
        .rounded(px(width * cards::NAME_BAR_HEIGHT_RATIO * 0.5))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(rgb(cards::PARCHMENT_FROM), 0.0),
            linear_color_stop(rgb(cards::PARCHMENT_TO), 1.0),
        ))
        .border(px(width * cards::RIM_WIDTH_RATIO))
        .border_color(rgb(bar.tint))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(width * 0.01))
        .pl(px(width * 0.04))
        .pr(px(width * 0.015))
        .overflow_hidden()
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .truncate()
                .font_family("Cinzel")
                .font_weight(FontWeight::BOLD)
                .text_size(px(width * cards::NAME_TEXT_RATIO))
                .text_color(rgb(cards::INK))
                .child(bar.name),
        )
        .children(icons)
        .into_any_element()
}

// no test_usage necessary
