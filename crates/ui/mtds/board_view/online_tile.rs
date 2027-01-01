use std::sync::Arc;

use gpui::{
    AnyElement, FontWeight, IntoElement, ParentElement, Styled, SvgRenderer, div, px, rgb, rgba,
};
use verdigris_server::ManaCostSymbol;

use crate::cards;
use crate::views;

const NARROW_TILE: f32 = 180.0;

pub fn online_tile(
    label_text: &str,
    sub: &str,
    selected: bool,
    symbols: &[String],
    width: f32,
    height: f32,
) -> AnyElement {
    let renderer = SvgRenderer::new(Arc::new(()));
    let mut texts = div().flex().flex_col().child(
        div()
            .font_family("Alegreya")
            .font_weight(FontWeight::EXTRA_BOLD)
            .text_size(px(19.0))
            .text_color(rgb(views::CREAM_TEXT))
            .child(label_text.to_owned()),
    );
    if !sub.is_empty() {
        texts = texts.child(
            div()
                .font_family("Inter")
                .text_size(px(12.0))
                .text_color(rgba(views::TEXT_SUBDUED))
                .child(sub.to_owned()),
        );
    }
    let is_narrow = width < NARROW_TILE && !symbols.is_empty();
    let mut row = div()
        .w(px(width))
        .h(px(height))
        .flex()
        .rounded(px(10.0))
        .border(px(1.5))
        .px(px(14.0))
        .child(texts);
    row = if is_narrow {
        row.flex_col().items_start().justify_center().gap(px(4.0))
    } else {
        row.flex_row().items_center().justify_between()
    };
    if selected {
        row = row.border_color(rgb(0x00d9_b56a)).bg(rgba(0xc9a2_4a1f));
    } else {
        row = row.border_color(rgba(views::TEXT_BORDER)).bg(rgba(0xffff_ff08));
    }
    let mut pips = div().flex().flex_row().gap(px(4.0));
    for symbol in symbols {
        let cost = match symbol.as_str() {
            "W" => ManaCostSymbol::White,
            "U" => ManaCostSymbol::Blue,
            "B" => ManaCostSymbol::Black,
            "R" => ManaCostSymbol::Red,
            _ => ManaCostSymbol::Green,
        };
        pips = pips.child(
            cards::ManaSymbolIcon {
                symbol: cost,
                diameter: 17.0,
            }
            .element(&renderer, 1.0),
        );
    }
    if !symbols.is_empty() {
        row = row.child(pips);
    }
    row.into_any_element()
}

// no test_usage necessary
