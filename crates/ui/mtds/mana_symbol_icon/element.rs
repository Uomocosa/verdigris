use gpui::{
    FontWeight, IntoElement, ParentElement, Styled, div, img, linear_color_stop, linear_gradient,
    px, rgb,
};
use verdigris_rule_engine::cards::ManaSymbol;

use crate::cards;

pub fn element(icon: &cards::ManaSymbolIcon) -> gpui::AnyElement {
    let diameter = icon.diameter;
    if let Some(path) = cards::ManaSymbolIcon::svg_path(icon.symbol) {
        return img(path.as_path()).w(px(diameter)).h(px(diameter)).into_any_element();
    }
    let background = match icon.symbol {
        ManaSymbol::Hybrid(first, second) | ManaSymbol::PhyrexianHybrid(first, second) => {
            linear_gradient(
                45.0,
                linear_color_stop(rgb(cards::ManaSymbolIcon::color_fill(first)), 0.5),
                linear_color_stop(rgb(cards::ManaSymbolIcon::color_fill(second)), 0.5),
            )
        }
        ManaSymbol::TwoHybrid(color) | ManaSymbol::ColorlessHybrid(color) => linear_gradient(
            45.0,
            linear_color_stop(rgb(cards::ManaSymbolIcon::color_fill(color)), 0.5),
            linear_color_stop(rgb(cards::MANA_GENERIC), 0.5),
        ),
        ManaSymbol::Half(Some(color)) => linear_gradient(
            90.0,
            linear_color_stop(rgb(cards::ManaSymbolIcon::color_fill(color)), 0.5),
            linear_color_stop(rgb(cards::MANA_GENERIC), 0.5),
        ),
        _ => rgb(cards::ManaSymbolIcon::circle_fill(icon.symbol)).into(),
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
        .child(cards::ManaSymbolIcon::label(icon.symbol))
        .into_any_element()
}

// no test_usage necessary
