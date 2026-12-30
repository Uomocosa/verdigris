use gpui::{AnyElement, IntoElement, Styled, div, px};
use mirrorworks::Shape;

use crate::CardSnapshot;
use crate::cards::{self, CardImageCache};
use crate::layout;

pub fn battlefield_picture(
    card: &CardSnapshot,
    rect: layout::Rect,
    degrees: f32,
    cache: &CardImageCache,
    scale_factor: f32,
) -> AnyElement {
    let width_px =
        cards::TiltedImage::whole_number(rect.width * scale_factor).saturating_mul(2).max(1);
    let source = cards::CardPicture::try_from_card(card, cache)
        .and_then(|picture| picture.picture(Shape::Battlefield, width_px));
    source.map_or_else(
        || div().w(px(rect.width)).h(px(rect.height)).into_any_element(),
        |source| {
            cards::TiltedImage {
                source,
                degrees,
                width: rect.width,
                height: rect.height,
            }
            .into_any_element()
        },
    )
}

// no test_usage necessary
