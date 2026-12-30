use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use mirrorworks::Shape;

use crate::CardSnapshot;
use crate::cards::{self, CardImageCache};

#[must_use]
pub fn face_visual(
    card: &CardSnapshot,
    width: f32,
    height: f32,
    picture_width: f32,
    degrees: f32,
    cache: &CardImageCache,
    scale_factor: f32,
) -> AnyElement {
    let (rotated_width, rotated_height) =
        cards::TiltedImage::rotated_bounds(width, height, degrees);
    let box_height = rotated_height.max(height);
    let source = cards::CardPicture::try_from_card(card, cache).and_then(|picture| {
        let width_px = cards::TiltedImage::whole_number(picture_width * scale_factor);
        picture.picture(Shape::Battlefield, width_px.saturating_mul(2).max(1))
    });
    source.map_or_else(
        || div().w(px(width)).h(px(height)).into_any_element(),
        |source| {
            div()
                .absolute()
                .left(px((rotated_width - width) * 0.5))
                .top(px((box_height - height) * 0.5))
                .child(cards::TiltedImage {
                    source,
                    degrees,
                    width,
                    height,
                })
                .into_any_element()
        },
    )
}

#[cfg(test)]
mod tests {
    use crate::cards::CardImageCache;
    use crate::testing;

    use super::face_visual;

    #[test]
    fn test_usage() {
        let card =
            testing::card_snapshot_for_preview(testing::CardPreviewState::TappedGrizzlyBears);
        let cache = CardImageCache::offline();
        let _ = face_visual(&card, 110.0, 86.0, 110.0, 12.0, &cache, 1.0);
        assert!(card.is_tapped());
    }
}
