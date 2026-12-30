use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use mirrorworks::Shape;

use crate::CardSnapshot;
use crate::CardVisibility;
use crate::ZoneKind;
use crate::cards;
use crate::constants;
use crate::layout;
use crate::views::{self, CountStack, HandFan};

pub fn pile_layer(
    card: &CardSnapshot,
    zone: ZoneKind,
    rect: layout::Rect,
    pile_count: usize,
    picture_width: f32,
    cache: &cards::CardImageCache,
    scale_factor: f32,
) -> AnyElement {
    let underlayers = if pile_count <= 1 {
        0
    } else if pile_count <= 5 {
        views::PILE_STACK_SMALL
    } else if pile_count <= 15 {
        views::PILE_STACK_MEDIUM
    } else {
        views::PILE_STACK_LARGE
    };
    let layer_offset = views::PILE_STACK_OFFSET * rect.height / 90.0;
    let pad = layer_offset * HandFan::scalar_count(underlayers);
    let corner_radius = rect.width * constants::CARD_CORNER_RATIO;
    let mut pile = div()
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .relative()
        .w(px(rect.width + pad))
        .h(px(rect.height + pad));
    for index in 0..underlayers {
        let shift = layer_offset * HandFan::scalar_count(index);
        pile = pile.child(
            div()
                .absolute()
                .left(px(shift))
                .top(px(shift))
                .w(px(rect.width))
                .h(px(rect.height))
                .rounded(px(corner_radius))
                .overflow_hidden()
                .child(CountStack::back_layer(
                    corner_radius,
                    rect.width,
                    rect.height,
                    scale_factor,
                )),
        );
    }
    let top = if zone == ZoneKind::Graveyard && card.visibility == CardVisibility::Front {
        let width_px = cards::TiltedImage::whole_number(picture_width * scale_factor).max(1);
        let mut face = div()
            .absolute()
            .left(px(pad))
            .top(px(pad))
            .relative()
            .w(px(rect.width))
            .h(px(rect.height))
            .rounded(px(corner_radius))
            .shadow(cards::CardPicture::actionable_shadows(card, rect.width));
        if let Some(source) = cards::CardPicture::try_from_card(card, cache)
            .and_then(|picture| picture.picture(Shape::Full, width_px))
        {
            face = face.child(cards::TiltedImage {
                source,
                degrees: 0.0,
                width: rect.width,
                height: rect.height,
            });
        }
        face
    } else {
        div()
            .absolute()
            .left(px(pad))
            .top(px(pad))
            .w(px(rect.width))
            .h(px(rect.height))
            .rounded(px(corner_radius))
            .overflow_hidden()
            .child(CountStack::back_layer(
                corner_radius,
                rect.width,
                rect.height,
                scale_factor,
            ))
    };
    let badge = CountStack {
        label: "Graveyard".to_owned(),
        count: pile_count,
        top: None,
        card_height: rect.height,
        on_hover: None,
        hidden_top: false,
    }
    .count_badge();
    pile.child(top).child(badge).into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::ZoneKind;
    use crate::cards::CardImageCache;
    use crate::layout::Rect;
    use crate::testing;

    use super::pile_layer;

    #[test]
    fn test_usage() {
        let card =
            testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedGrizzlyBears);
        let cache = CardImageCache::offline();
        pile_layer(
            &card,
            ZoneKind::Graveyard,
            Rect {
                x: 0.0,
                y: 0.0,
                width: 64.0,
                height: 90.0,
            },
            3,
            64.0,
            &cache,
            1.0,
        );
        assert_eq!(card.name(), "Grizzly Bears");
    }
}
