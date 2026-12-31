use crate::ManaCostSymbol;
use gpui::{
    FontWeight, IntoElement, ParentElement, Styled, SvgRenderer, div, linear_color_stop,
    linear_gradient, px, rgb,
};

use crate::cards;

pub fn element(
    icon: &cards::ManaSymbolIcon,
    renderer: &SvgRenderer,
    scale_factor: f32,
) -> gpui::AnyElement {
    let diameter = icon.diameter;
    if let Some(image) = icon.image(renderer, scale_factor) {
        return cards::ManaSymbolIcon::svg_with_shadow(&image, diameter);
    }
    let background = match &icon.symbol {
        ManaCostSymbol::Hybrid(first, second) | ManaCostSymbol::PhyrexianHybrid(first, second) => {
            linear_gradient(
                45.0,
                linear_color_stop(rgb(cards::ManaSymbolIcon::color_fill(*first)), 0.5),
                linear_color_stop(rgb(cards::ManaSymbolIcon::color_fill(*second)), 0.5),
            )
        }
        ManaCostSymbol::TwoHybrid(color) | ManaCostSymbol::ColorlessHybrid(color) => {
            linear_gradient(
                45.0,
                linear_color_stop(rgb(cards::ManaSymbolIcon::color_fill(*color)), 0.5),
                linear_color_stop(rgb(cards::MANA_GENERIC), 0.5),
            )
        }
        ManaCostSymbol::Half(Some(color)) => linear_gradient(
            90.0,
            linear_color_stop(rgb(cards::ManaSymbolIcon::color_fill(*color)), 0.5),
            linear_color_stop(rgb(cards::MANA_GENERIC), 0.5),
        ),
        _ => rgb(cards::ManaSymbolIcon::circle_fill(&icon.symbol)).into(),
    };
    div()
        .w(px(diameter))
        .h(px(diameter))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .border(px(diameter * 0.05))
        .border_color(rgb(cards::INK))
        .bg(background)
        .font_family("Inter")
        .font_weight(FontWeight::BOLD)
        .text_size(px(diameter * 0.42))
        .text_color(rgb(cards::INK))
        .child(cards::ManaSymbolIcon::label(&icon.symbol))
        .into_any_element()
}

// no test_usage necessary
