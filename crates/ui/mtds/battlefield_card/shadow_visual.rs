use crate::views;
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use mirrorworks::Shape;

use crate::CardView;
use crate::cards::{self, CardImageCache};

#[must_use]
pub fn shadow_visual(
    card: &CardView,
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
    let pad = width * 28.0 / 140.0;
    let shadow_width = pad.mul_add(2.0, width);
    let shadow_height = pad.mul_add(2.0, height);
    let source = cards::CardPicture::try_from_card(card, cache).and_then(|picture| {
        let width_px = cards::TiltedImage::whole_number(picture_width * scale_factor);
        picture.picture(Shape::Battlefield, width_px.saturating_mul(2).max(1))
    });
    let shadow_source = source.as_ref().and_then(|source| {
        cards::TiltedImage::shadow_source(
            source,
            width,
            if card.is_selected() {
                views::SELECTED_GLOW
            } else if card.is_playable() {
                views::PLAYABLE_GLOW
            } else {
                0
            },
        )
    });
    shadow_source.map_or_else(
        || {
            div()
                .absolute()
                .left(px((rotated_width - width) * 0.5))
                .top(px((box_height - height) * 0.5))
                .w(px(width))
                .h(px(height))
                .rounded(px(cards::BattlefieldCard::corner_radius(width)))
                .shadow(cards::CardPicture::actionable_shadows(card, width))
                .into_any_element()
        },
        |shadow| {
            div()
                .absolute()
                .left(px(shadow_width.mul_add(-0.5, rotated_width * 0.5)))
                .top(px(shadow_height.mul_add(-0.5, box_height * 0.5)))
                .child(cards::TiltedImage {
                    source: shadow,
                    degrees,
                    width: shadow_width,
                    height: shadow_height,
                })
                .into_any_element()
        },
    )
}

#[cfg(test)]
mod tests {
    use crate::cards::CardImageCache;
    use crate::testing;

    use super::shadow_visual;

    #[test]
    fn test_usage() {
        let card = testing::card_view_for_preview(testing::CardPreviewState::UntappedGrizzlyBears);
        let cache = CardImageCache::offline();
        let _ = shadow_visual(&card, 110.0, 86.0, 110.0, 12.0, &cache, 1.0);
        assert_eq!(card.name(), "Grizzly Bears");
    }
}
