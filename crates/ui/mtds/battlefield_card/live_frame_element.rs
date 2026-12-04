use std::path::PathBuf;

use gpui::{
    AnyElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage as _, div, img, px, rgb,
};

use crate::cards;

const CARD_ASSET_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/cards/");

pub fn live_frame_element(
    view: &cards::BattlefieldCard,
    scale: f32,
    snake_name: &str,
) -> AnyElement {
    let width = view.width;
    let height = view.height;
    let frame_inset = (cards::FIELD_PADDING_PX + cards::FIELD_RIM_PX) * scale;
    let inner_width = 2.0_f32.mul_add(-frame_inset, width);
    let tint = cards::CardFrame::frame_tint(&view.card.colors());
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
            name: view.card.name().to_owned(),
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
    cards::CardFrame {
        width,
        height,
        corner_radius: width * cards::FIELD_FRAME_CORNER_RATIO,
        padding: cards::FIELD_PADDING_PX * scale,
        rim_width: cards::FIELD_RIM_PX * scale,
        colors: view.card.colors(),
        shadows: cards::CardFrame::actionable_shadows(&view.card),
        children,
    }
    .element()
}

// no test_usage necessary
