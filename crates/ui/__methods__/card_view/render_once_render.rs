use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, ease_in_out, px, rgb,
};

use crate::views::{
    CARD_BORDER, CARD_TILE_HEIGHT, CARD_TILE_WIDTH, CREATURE_TINT, CardView, LAND_TINT,
    TAP_ANIMATION_MS, TAPPED_CARD_OPACITY, TAPPED_CARD_TILE_HEIGHT, TAPPED_CARD_TILE_OFFSET,
    TAPPED_CARD_TILE_WIDTH,
};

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
    let is_tapped = view.card.tapped;
    let mut tile = div()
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
    if is_tapped {
        tile = tile.child(div().text_xs().child("tapped"));
    }
    let tile = tile.id(view.card.entity.to_bits());
    let tile = if let Some(on_click) = view.on_click {
        tile.on_click(on_click)
    } else {
        tile
    };
    let animation_id = format!("card-tap-{}-{is_tapped}", view.card.entity.to_bits());
    tile.with_animation(
        animation_id,
        Animation::new(Duration::from_millis(TAP_ANIMATION_MS)).with_easing(ease_in_out),
        move |tile, progress| {
            if is_tapped {
                tile.w(px(
                    (TAPPED_CARD_TILE_WIDTH - CARD_TILE_WIDTH).mul_add(progress, CARD_TILE_WIDTH)
                ))
                .h(px((CARD_TILE_HEIGHT - TAPPED_CARD_TILE_HEIGHT)
                    .mul_add(-progress, CARD_TILE_HEIGHT)))
                .ml(px(TAPPED_CARD_TILE_OFFSET * progress))
                .opacity((1.0 - TAPPED_CARD_OPACITY).mul_add(-progress, 1.0))
            } else {
                tile.w(px(CARD_TILE_WIDTH)).h(px(CARD_TILE_HEIGHT)).opacity(1.0)
            }
        },
    )
}

// no test_usage necessary
