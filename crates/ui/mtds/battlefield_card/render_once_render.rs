use gpui::{
    AnimationExt, App, ClickEvent, InteractiveElement as _, IntoElement, ParentElement,
    SpringAnimation, SpringConfig, StatefulInteractiveElement as _, Styled, Window, div, px,
};

use crate::cards::{self, CardImageCache};
use crate::views::{TAPPED_CARD_OPACITY, TAPPED_TILT_DEG};

const TAP_SPRING: SpringConfig = SpringConfig::new(256.0, 32.0, 1.0);

pub fn render_once_render(
    view: cards::BattlefieldCard,
    _window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    cx.default_global::<CardImageCache>();
    let images = cx.global::<CardImageCache>().clone();
    let width = view.width;
    let height = view.height;
    let card = view.card;
    let mut tile = div().id(card.entity.to_bits()).relative();
    if let Some(handler) = view.on_click {
        tile = tile.on_click(
            move |event: &ClickEvent, window: &mut Window, app: &mut App| {
                handler(event, window, app);
            },
        );
    }
    let tap_target = f32::from(card.is_tapped());
    tile.with_spring(
        format!("card-tap-{}", card.entity.to_bits()),
        SpringAnimation::new(TAP_SPRING).to(tap_target).from(tap_target),
        move |tile, tap_progress| {
            let angle = TAPPED_TILT_DEG * tap_progress;
            let (rotated_width, _) = cards::TiltedImage::rotated_bounds(width, height, angle);
            let face = if cards::TiltedImage::whole_degrees(angle) == 0 {
                cards::BattlefieldCard::live_tile(&card, width, height, &images)
            } else {
                div()
                    .absolute()
                    .left(px((rotated_width - width) * 0.5))
                    .child(cards::FieldTilePicture {
                        face: cards::FieldTileFace::from_card(&card, &images),
                        degrees: angle,
                        width,
                        height,
                    })
                    .into_any_element()
            };
            tile.w(px(rotated_width))
                .h(px(height))
                .opacity((1.0 - TAPPED_CARD_OPACITY).mul_add(-tap_progress, 1.0))
                .child(face)
        },
    )
}

// no test_usage necessary
