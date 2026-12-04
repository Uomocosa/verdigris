use std::path::PathBuf;

use gpui::{
    AnimationExt, App, ClickEvent, InteractiveElement as _, IntoElement, ObjectFit, ParentElement,
    SpringAnimation, SpringConfig, StatefulInteractiveElement as _, Styled, StyledImage as _,
    Window, div, hsla, img, px, rgb,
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
    let frame_inset = (cards::FIELD_PADDING_PX + cards::FIELD_RIM_PX) * scale;
    let inner_width = 2.0_f32.mul_add(-frame_inset, width);
    let tint = cards::CardFrame::frame_tint(&view.card.colors());
    let name = view.card.name().to_owned();
    let snake_name = name.to_lowercase().replace(' ', "_");
    let art_path = PathBuf::from(format!("{CARD_ASSET_DIR}{snake_name}__art_crop.jpg"));
    let art_height = width.mul_add(
        -cards::FIELD_NAME_BAR_RATIO,
        2.0_f32.mul_add(-frame_inset, height),
    );
    let art = if art_path.exists() {
        img(art_path.as_path())
            .object_fit(ObjectFit::Cover)
            .size_full()
            .rounded(px(cards::FIELD_RIM_PX * scale))
            .into_any_element()
    } else {
        div().size_full().bg(rgb(tint)).into_any_element()
    };
    let counter_badge = cards::HandCard::counter_badge(
        &view.card.counter_labels(),
        cards::CARD_REFERENCE_WIDTH * scale,
    );
    let children = vec![
        cards::NameBar {
            width: inner_width,
            height: width * cards::FIELD_NAME_BAR_RATIO,
            text_size: width * cards::FIELD_NAME_TEXT_RATIO,
            name,
            mana_symbols: Vec::new(),
            tint,
        }
        .element(),
        div()
            .relative()
            .w(px(inner_width))
            .h(px(art_height))
            .child(art)
            .children(counter_badge)
            .into_any_element(),
    ];
    let frame = cards::CardFrame {
        width,
        height,
        corner_radius: width * cards::FIELD_FRAME_CORNER_RATIO,
        padding: cards::FIELD_PADDING_PX * scale,
        rim_width: cards::FIELD_RIM_PX * scale,
        colors: view.card.colors(),
        shadows: cards::CardFrame::actionable_shadows(&view.card),
        children,
    }
    .element();
    let mut tile = div().id(view.card.entity.to_bits()).relative().child(frame);
    if view.card.is_creature() && view.card.power_toughness().is_some() {
        tile = tile.child(
            cards::PtBox {
                width: width * cards::FIELD_PT_WIDTH_RATIO,
                height: width * cards::FIELD_PT_HEIGHT_RATIO,
                corner_radius: width * cards::PT_RADIUS_RATIO,
                border_width: cards::FIELD_RIM_PX * scale,
                text_size: width * cards::FIELD_PT_TEXT_RATIO,
                bottom_inset: frame_inset,
                right_inset: frame_inset,
                card: view.card.clone(),
            }
            .element(),
        );
    }
    let tile = if let Some(on_click) = view.on_click {
        tile.on_click(
            move |event: &ClickEvent, window: &mut Window, app: &mut App| {
                on_click(event, window, app);
            },
        )
    } else {
        tile
    };
    let is_tapped = view.card.is_tapped();
    let tap_target = if is_tapped { 1.0 } else { 0.0 };
    tile.with_spring(
        format!("card-tap-{}", view.card.entity.to_bits()),
        SpringAnimation::new(TAP_SPRING).to(tap_target).from(tap_target),
        move |tile, tap_progress| {
            tile.w(px((height - width).mul_add(tap_progress, width)))
                .h(px((width - height).mul_add(tap_progress, height)))
                .ml(px(TAPPED_CARD_TILE_OFFSET * scale * tap_progress))
                .opacity((1.0 - TAPPED_CARD_OPACITY).mul_add(-tap_progress, 1.0))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(width * cards::FIELD_FRAME_CORNER_RATIO))
                        .bg(hsla(0.0, 0.0, 0.0, TAPPED_ART_DARKEN * tap_progress)),
                )
        },
    )
}

// no test_usage necessary
