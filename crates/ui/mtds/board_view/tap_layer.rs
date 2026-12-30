use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::BoardMotion;
use crate::BoardView;
use crate::TapMotion;
use crate::cards;

pub fn tap_layer(
    tap: &TapMotion,
    elapsed_ms: u32,
    cache: &cards::CardImageCache,
    scale_factor: f32,
) -> AnyElement {
    let rect = BoardMotion::tap_rect_at(tap, elapsed_ms);
    let angle = BoardMotion::angle_at(tap, elapsed_ms);
    let grey = BoardMotion::grey_at(tap, elapsed_ms);
    let centre_x = rect.width.mul_add(0.5, rect.x);
    let centre_y = rect.height.mul_add(0.5, rect.y);
    let (rotated_width, rotated_height) =
        cards::TiltedImage::rotated_bounds(rect.width, rect.height, angle);
    let box_height = rotated_height.max(rect.height);
    let plain = tap.to_card.clone().with_tapped(false);
    let tapped = tap.to_card.clone().with_tapped(true);
    div()
        .absolute()
        .left(px(rotated_width.mul_add(-0.5, centre_x)))
        .top(px(box_height.mul_add(-0.5, centre_y)))
        .relative()
        .w(px(rotated_width))
        .h(px(box_height))
        .child(cards::BattlefieldCard::shadow_visual(
            &plain,
            rect.width,
            rect.height,
            tap.to_rect.width,
            angle,
            cache,
            scale_factor,
        ))
        .child(cards::BattlefieldCard::face_visual(
            &plain,
            rect.width,
            rect.height,
            tap.to_rect.width,
            angle,
            cache,
            scale_factor,
        ))
        .child(BoardView::with_opacity(
            cards::BattlefieldCard::face_visual(
                &tapped,
                rect.width,
                rect.height,
                tap.to_rect.width,
                angle,
                cache,
                scale_factor,
            ),
            grey,
        ))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::TapMotion;
    use crate::cards::CardImageCache;
    use crate::layout;
    use crate::testing;

    use super::tap_layer;

    #[test]
    fn test_usage() {
        let card = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let tap = TapMotion {
            from_card: card.clone(),
            to_card: card,
            seat: 0,
            from_rect: layout::Rect {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            },
            to_rect: layout::Rect {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            },
            angle_from: 0.0,
            angle_to: 12.0,
            grey_from: 0.0,
            grey_to: 1.0,
            delay_ms: 0,
            duration_ms: 160,
        };
        tap_layer(&tap, 80, &CardImageCache::offline(), 1.0);
        assert_eq!(tap.angle_to, 12.0);
    }
}
