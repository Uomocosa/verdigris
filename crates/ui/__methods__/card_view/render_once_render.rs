use std::path::PathBuf;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, ease_in_out, px, rgb,
};

use crate::views::{
    CARD_ASPECT, CARD_BACK_TINT, CARD_BORDER, CREATURE_TINT, CardFace, CardView, FIELD_BORDER,
    FIELD_TILE_HEIGHT, FIELD_TILE_WIDTH, HAND_CARD_HEIGHT, LAND_TINT, PILE_CARD_HEIGHT,
    TAP_ANIMATION_MS, TAPPED_CARD_OPACITY, TAPPED_CARD_TILE_OFFSET,
};

const CARD_ASSET_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/cards/");

pub fn render_once_render(view: CardView, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let tint = if view.card.is_land {
        rgb(LAND_TINT)
    } else {
        rgb(CREATURE_TINT)
    };
    let (width, height) = match view.face {
        CardFace::Full => (HAND_CARD_HEIGHT * CARD_ASPECT, HAND_CARD_HEIGHT),
        CardFace::Field => (FIELD_TILE_WIDTH, FIELD_TILE_HEIGHT),
        CardFace::Back => (PILE_CARD_HEIGHT * CARD_ASPECT, PILE_CARD_HEIGHT),
    };
    let snake_name = view.card.name.to_lowercase().replace(' ', "_");
    let image_path = view
        .face
        .image_suffix()
        .map(|suffix| PathBuf::from(format!("{CARD_ASSET_DIR}{snake_name}{suffix}")));
    let image = image_path.as_ref().filter(|path| path.exists()).map(PathBuf::as_path);
    let content = match view.face {
        CardFace::Full => view.full_tile(image),
        CardFace::Field => view.field_tile(image),
        CardFace::Back => div().size_full().bg(rgb(CARD_BACK_TINT)).into_any_element(),
    };

    let mut tile = div()
        .w(px(width))
        .h(px(height))
        .flex()
        .flex_col()
        .rounded(px(8.0))
        .overflow_hidden()
        .bg(tint)
        .child(content);
    if view.face == CardFace::Field {
        tile = tile.border(px(FIELD_BORDER)).border_color(rgb(CARD_BORDER));
    }
    let tile = tile.id(view.card.entity.to_bits());
    let tile = if let Some(on_click) = view.on_click {
        tile.on_click(on_click)
    } else {
        tile
    };
    let is_tapped = view.card.tapped;
    let animation_id = format!("card-tap-{}-{is_tapped}", view.card.entity.to_bits());
    tile.with_animation(
        animation_id,
        Animation::new(Duration::from_millis(TAP_ANIMATION_MS)).with_easing(ease_in_out),
        move |tile, progress| {
            if is_tapped {
                tile.w(px((height - width).mul_add(progress, width)))
                    .h(px((width - height).mul_add(progress, height)))
                    .ml(px(TAPPED_CARD_TILE_OFFSET * progress))
                    .opacity((1.0 - TAPPED_CARD_OPACITY).mul_add(-progress, 1.0))
            } else {
                tile.w(px(width)).h(px(height)).opacity(1.0)
            }
        },
    )
}

// no test_usage necessary
