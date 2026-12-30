use gpui::{
    App, ClickEvent, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};
use mirrorworks::Shape;

use crate::cards::{self, CardImageCache};

pub fn render_once_render(
    view: cards::HandCard,
    window: &Window,
    cx: &mut App,
) -> impl IntoElement {
    cx.default_global::<CardImageCache>();
    let images = cx.global::<CardImageCache>().clone();
    let width = view.width;
    let height = cards::HandCard::height_for(width);
    let card = view.card;
    let mut tile = div()
        .id(card.entity.to_bits())
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded(px(cards::HandCard::corner_radius(width)))
        .shadow(cards::CardPicture::actionable_shadows(&card, width));
    if let Some(source) = cards::CardPicture::try_from_card(&card, &images).and_then(|picture| {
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
    if let Some(on_click) = view.on_click {
        tile.on_click(
            move |event: &ClickEvent, window: &mut Window, app: &mut App| {
                on_click(event, window, app);
            },
        )
    } else {
        tile
    }
}

// no test_usage necessary
