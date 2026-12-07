use gpui::{
    AnyElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage as _, div, img, px, rgb,
};

use crate::CardSnapshot;
use crate::cards::{self, CardImageCache, CardImageKind};
use crate::layout;

pub fn live_tile(
    card: &CardSnapshot,
    width: f32,
    height: f32,
    cache: &CardImageCache,
) -> AnyElement {
    let scale = width / layout::PREFERRED_FIELD_TILE_WIDTH;
    let inset = (cards::FIELD_PADDING_PX + cards::FIELD_RIM_PX) * scale;
    let inner_width = 2.0_f32.mul_add(-inset, width);
    let tint = cards::CardFrame::frame_tint(&card.colors());
    let name = card.name().to_owned();
    let art_path = cache.path_for(&name, CardImageKind::ArtCrop);
    if !art_path.exists() {
        cache.request(&name);
    }
    let art_height = width.mul_add(
        -cards::FIELD_NAME_BAR_RATIO,
        2.0_f32.mul_add(-inset, height),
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
    let mut face = div().child(
        cards::CardFrame {
            width,
            height,
            corner_radius: width * cards::FIELD_FRAME_CORNER_RATIO,
            padding: cards::FIELD_PADDING_PX * scale,
            rim_width: cards::FIELD_RIM_PX * scale,
            colors: card.colors(),
            shadows: cards::CardFrame::actionable_shadows(card),
            children: vec![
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
                    .children(cards::HandCard::counter_badge(
                        &card.counter_labels(),
                        cards::CARD_REFERENCE_WIDTH * scale,
                    ))
                    .into_any_element(),
            ],
        }
        .element(),
    );
    if card.is_creature() && card.power_toughness().is_some() {
        face = face.child(
            cards::PtBox {
                width: width * cards::FIELD_PT_WIDTH_RATIO,
                height: width * cards::FIELD_PT_HEIGHT_RATIO,
                corner_radius: width * cards::PT_RADIUS_RATIO,
                border_width: cards::FIELD_RIM_PX * scale,
                text_size: width * cards::FIELD_PT_TEXT_RATIO,
                bottom_inset: inset,
                right_inset: inset,
                card: card.clone(),
            }
            .element(),
        );
    }
    face.into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::CardSnapshot;
    use crate::cards::CardImageCache;
    use crate::layout;
    use crate::testing::{CardPreviewState, card_snapshot_for_preview};

    use super::live_tile;

    #[test]
    fn test_usage() {
        let card: CardSnapshot = card_snapshot_for_preview(CardPreviewState::UntappedGrizzlyBears);
        let _face = live_tile(
            &card,
            layout::PREFERRED_FIELD_TILE_WIDTH,
            layout::PREFERRED_FIELD_TILE_HEIGHT,
            &CardImageCache::offline(),
        );
        assert_eq!(card.name(), "Grizzly Bears");
    }
}
