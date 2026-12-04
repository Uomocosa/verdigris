use std::path::PathBuf;

use gpui::{
    AnimationExt, App, ClickEvent, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    SpringAnimation, SpringConfig, StatefulInteractiveElement, Styled, StyledImage as _, Window,
    div, hsla, img, px, rgb,
};

use crate::views::{
    CARD_ASPECT, CARD_BACK_TINT, CARD_BORDER, CARD_CORNER_RATIO, CREATURE_TINT, CardFace, CardView,
    FIELD_BORDER, FIELD_TILE_HEIGHT, FIELD_TILE_RADIUS, FIELD_TILE_WIDTH, HAND_CARD_HEIGHT,
    INSPECT_CARD_HEIGHT, LAND_TINT, PILE_CARD_HEIGHT, PLAYABLE_GLOW, TAPPED_ART_DARKEN,
    TAPPED_CARD_OPACITY, TAPPED_CARD_TILE_OFFSET,
};

const CARD_ASSET_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/cards/");
const CARD_BACK_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/cards/card_back.jpg");
const TAP_SPRING: SpringConfig = SpringConfig::new(256.0, 32.0, 1.0);

pub fn render_once_render(view: CardView, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let tint = if view.card.is_land {
        rgb(LAND_TINT)
    } else {
        rgb(CREATURE_TINT)
    };
    let (width, height) = match view.face {
        CardFace::Full => (HAND_CARD_HEIGHT * CARD_ASPECT, HAND_CARD_HEIGHT),
        CardFace::Inspect => (INSPECT_CARD_HEIGHT * CARD_ASPECT, INSPECT_CARD_HEIGHT),
        CardFace::Field(tile_height) => (
            tile_height * FIELD_TILE_WIDTH / FIELD_TILE_HEIGHT,
            tile_height,
        ),
        CardFace::Back => (PILE_CARD_HEIGHT * CARD_ASPECT, PILE_CARD_HEIGHT),
        CardFace::Pile(pile_height) => (pile_height * CARD_ASPECT, pile_height),
    };
    let corner_radius = match view.face {
        CardFace::Full | CardFace::Back | CardFace::Pile(_) | CardFace::Inspect => {
            width * CARD_CORNER_RATIO
        }
        CardFace::Field(tile_height) => FIELD_TILE_RADIUS * tile_height / FIELD_TILE_HEIGHT,
    };
    let snake_name = view.card.name.to_lowercase().replace(' ', "_");
    let image_path = view
        .face
        .image_suffix()
        .map(|suffix| PathBuf::from(format!("{CARD_ASSET_DIR}{snake_name}{suffix}")));
    let image = image_path.as_ref().filter(|path| path.exists()).map(PathBuf::as_path);
    let back_image = std::path::Path::new(CARD_BACK_PATH);
    let back_image = back_image.exists().then_some(back_image);
    let content = match view.face {
        CardFace::Full | CardFace::Pile(_) | CardFace::Inspect => {
            view.full_tile(image, corner_radius)
        }
        CardFace::Field(tile_height) => view.field_tile(image, corner_radius, tile_height),
        CardFace::Back => back_image.map_or_else(
            || {
                div()
                    .size_full()
                    .rounded(px(corner_radius))
                    .bg(rgb(CARD_BACK_TINT))
                    .into_any_element()
            },
            |path| {
                img(path)
                    .object_fit(ObjectFit::Cover)
                    .size_full()
                    .rounded(px(corner_radius))
                    .into_any_element()
            },
        ),
    };

    let mut tile = div()
        .w(px(width))
        .h(px(height))
        .flex()
        .flex_col()
        .rounded(px(corner_radius))
        .overflow_hidden()
        .relative()
        .bg(tint)
        .child(content);
    if matches!(view.face, CardFace::Field(_)) {
        tile = tile.border(px(FIELD_BORDER)).border_color(rgb(CARD_BORDER));
    }
    if view.card.playable && !matches!(view.face, CardFace::Back) {
        tile = tile.border_2().border_color(rgb(PLAYABLE_GLOW));
    }
    let tile = tile.id(view.card.entity.to_bits());
    let tile = if let Some(on_click) = view.on_click {
        tile.on_click(
            move |event: &ClickEvent, window: &mut Window, app: &mut App| {
                on_click(event, window, app);
            },
        )
    } else {
        tile
    };
    let is_tapped = view.card.tapped;
    let tap_target = if is_tapped { 1.0 } else { 0.0 };
    tile.with_spring(
        format!("card-tap-{}", view.card.entity.to_bits()),
        SpringAnimation::new(TAP_SPRING).to(tap_target).from(tap_target),
        move |tile, tap_progress| {
            tile.w(px((height - width).mul_add(tap_progress, width)))
                .h(px((width - height).mul_add(tap_progress, height)))
                .ml(px(TAPPED_CARD_TILE_OFFSET * tap_progress))
                .opacity((1.0 - TAPPED_CARD_OPACITY).mul_add(-tap_progress, 1.0))
                .child(
                    div().absolute().inset_0().rounded(px(corner_radius)).bg(hsla(
                        0.0,
                        0.0,
                        0.0,
                        TAPPED_ART_DARKEN * tap_progress,
                    )),
                )
        },
    )
}

// no test_usage necessary
