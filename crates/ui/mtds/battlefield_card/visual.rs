use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::CardSnapshot;
use crate::cards::{self, CardImageCache};

#[must_use]
pub fn visual(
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
    div()
        .relative()
        .w(px(rotated_width))
        .h(px(box_height))
        .child(cards::BattlefieldCard::shadow_visual(
            card,
            width,
            height,
            picture_width,
            degrees,
            cache,
            scale_factor,
        ))
        .child(cards::BattlefieldCard::face_visual(
            card,
            width,
            height,
            picture_width,
            degrees,
            cache,
            scale_factor,
        ))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::cards::CardImageCache;
    use crate::testing;

    use super::visual;

    #[test]
    fn test_usage() {
        let card =
            testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedGrizzlyBears);
        let cache = CardImageCache::offline();
        let _ = visual(&card, 110.0, 86.0, 110.0, 0.0, &cache, 1.0);
        let _ = visual(&card, 110.0, 86.0, 110.0, 12.0, &cache, 1.0);
        assert_eq!(card.name(), "Grizzly Bears");
    }
}
