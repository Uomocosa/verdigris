use gpui::{App, IntoElement, ParentElement as _, Styled, Window, div, px};
use mirrorworks::Shape;

use crate::cards;

pub fn render_once_render(
    view: cards::StackCard,
    window: &Window,
    cx: &mut App,
) -> impl IntoElement {
    cx.default_global::<cards::CardImageCache>();
    let cache = cx.global::<cards::CardImageCache>().clone();
    let cards::StackCard { card, width } = view;
    let height = cards::HandCard::height_for(width);
    let mut tile = div()
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded(px(cards::HandCard::corner_radius(width)))
        .shadow(cards::CardPicture::actionable_shadows(&card, width));
    if let Some(source) = cards::CardPicture::try_from_card(&card, &cache).and_then(|picture| {
        let width_px = cards::TiltedImage::whole_number(width * window.scale_factor());
        picture.picture(Shape::Full, width_px.max(1))
    }) {
        tile = tile.child(cards::TiltedImage {
            source,
            degrees: 0.0,
            width,
            height,
        });
    }
    tile.into_any_element()
}

// no test_usage necessary
