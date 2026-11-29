use gpui::{
    App, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window, div, px, rgb,
};

use crate::views::{CARD_BORDER, CREATURE_TINT, CardView, LAND_TINT};

pub fn render_once_render(view: CardView, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let tint = if view.card.is_land {
        rgb(LAND_TINT)
    } else {
        rgb(CREATURE_TINT)
    };
    let power_toughness = view
        .card
        .power_toughness
        .map_or_else(String::new, |pt| format!("{}/{}", pt.power, pt.toughness));
    let mut tile = div()
        .w(px(100.0))
        .h(px(140.0))
        .flex()
        .flex_col()
        .justify_between()
        .rounded(px(8.0))
        .border_1()
        .border_color(rgb(CARD_BORDER))
        .bg(tint)
        .p(px(6.0))
        .child(div().text_xs().child(view.card.name.clone()))
        .child(div().text_xs().justify_end().child(power_toughness));
    if view.card.tapped {
        tile = tile.opacity(0.5).child(div().text_xs().child("tapped"));
    }
    let tile = tile.id(view.card.entity.to_bits());
    if let Some(on_click) = view.on_click {
        tile.on_click(on_click)
    } else {
        tile
    }
}

// no test_usage necessary
