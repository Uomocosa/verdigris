use std::path::PathBuf;

use gpui::{
    AnimationExt, App, ClickEvent, InteractiveElement as _, IntoElement, ParentElement,
    SpringAnimation, SpringConfig, StatefulInteractiveElement as _, Styled, Window, div, hsla, px,
};

use crate::cards;
use crate::layout;
use crate::views::{TAPPED_ART_DARKEN, TAPPED_CARD_OPACITY, TAPPED_CARD_TILE_OFFSET};

const CARD_ASSET_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/cards/");
const TAP_SPRING: SpringConfig = SpringConfig::new(256.0, 32.0, 1.0);

pub fn render_once_render(
    view: cards::BattlefieldCard,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let width = view.width;
    let height = view.height;
    let scale = width / layout::PREFERRED_FIELD_TILE_WIDTH;
    let bits = view.card.entity.to_bits();
    let snake_name = view.card.name().to_lowercase().replace(' ', "_");
    let scan_path = PathBuf::from(format!("{CARD_ASSET_DIR}{snake_name}__normal.jpg"));
    let has_scan = scan_path.exists();
    let frame = view.live_frame_element(scale, &snake_name);
    let pt_box = view.live_pt_box_element(scale);
    let upright_counter_plate = view.upright_counter_plate(scale);
    let mut tile = div().id(bits).relative();
    if let Some(on_click) = view.on_click.clone() {
        tile = tile.on_click(
            move |event: &ClickEvent, window: &mut Window, app: &mut App| {
                on_click(event, window, app);
            },
        );
    }
    let tap_target = if view.card.is_tapped() { 1.0 } else { 0.0 };
    tile.with_spring(
        format!("card-tap-{bits}"),
        SpringAnimation::new(TAP_SPRING).to(tap_target).from(tap_target),
        move |tile, tap_progress| {
            let tile = tile
                .w(px((height - width).mul_add(tap_progress, width)))
                .h(px((width - height).mul_add(tap_progress, height)))
                .ml(px(TAPPED_CARD_TILE_OFFSET * scale * tap_progress))
                .opacity((1.0 - TAPPED_CARD_OPACITY).mul_add(-tap_progress, 1.0));
            let dark_overlay = div()
                .absolute()
                .inset_0()
                .rounded(px(width * cards::FIELD_FRAME_CORNER_RATIO))
                .bg(hsla(0.0, 0.0, 0.0, TAPPED_ART_DARKEN * tap_progress));
            if !has_scan || tap_progress <= 0.0 {
                let tile = tile.child(frame);
                if let Some(pt_box) = pt_box {
                    tile.child(pt_box).child(dark_overlay)
                } else {
                    tile.child(dark_overlay)
                }
            } else {
                let degrees = if tap_progress >= 1.0 {
                    90.0
                } else {
                    90.0 * tap_progress
                };
                let tile =
                    tile.child(view.rotated_card_face(&scan_path, degrees)).child(dark_overlay);
                if tap_progress < 1.0 {
                    tile
                } else if let Some(pt_box) = pt_box {
                    let tile = tile.child(pt_box);
                    if let Some(plate) = upright_counter_plate {
                        tile.child(plate)
                    } else {
                        tile
                    }
                } else if let Some(plate) = upright_counter_plate {
                    tile.child(plate)
                } else {
                    tile
                }
            }
        },
    )
}

// no test_usage necessary
