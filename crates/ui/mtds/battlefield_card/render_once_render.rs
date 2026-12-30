use gpui::{
    AnimationExt, App, ClickEvent, InteractiveElement as _, IntoElement, ParentElement as _,
    SpringAnimation, SpringConfig, StatefulInteractiveElement as _, Styled, Window, div, px,
};
use mirrorworks::Shape;

use crate::cards::{self, CardImageCache};
use crate::views;

const TAP_SPRING: SpringConfig = SpringConfig::new(256.0, 32.0, 1.0);

pub fn render_once_render(
    view: cards::BattlefieldCard,
    window: &Window,
    cx: &mut App,
) -> impl IntoElement {
    cx.default_global::<CardImageCache>();
    let images = cx.global::<CardImageCache>().clone();
    let width = view.width;
    let height = view.height;
    let card = view.card;
    let shadows = cards::CardPicture::actionable_shadows(&card, width);
    let corner = cards::BattlefieldCard::corner_radius(width);
    let source = cards::CardPicture::try_from_card(&card, &images).and_then(|picture| {
        let width_px = cards::TiltedImage::whole_number(width * window.scale_factor());
        picture.picture(Shape::Battlefield, width_px.saturating_mul(2).max(1))
    });
    let shadow_source = source
        .as_ref()
        .and_then(|source| cards::TiltedImage::shadow_source(source, width, card.is_playable()));
    let pad = width * 28.0 / 140.0;
    let mut tile = div().id(card.entity.to_bits()).relative().rounded(px(corner));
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
            let angle = views::TAPPED_TILT_DEG * tap_progress;
            let (rotated_width, rotated_height) =
                cards::TiltedImage::rotated_bounds(width, height, angle);
            let box_height = rotated_height.max(height);
            let shadow_width = pad.mul_add(2.0, width);
            let shadow_height = pad.mul_add(2.0, height);
            let shadow_face = shadow_source.as_ref().map_or_else(
                || {
                    div()
                        .absolute()
                        .left(px((rotated_width - width) * 0.5))
                        .top(px((box_height - height) * 0.5))
                        .w(px(width))
                        .h(px(height))
                        .rounded(px(corner))
                        .shadow(shadows.clone())
                        .into_any_element()
                },
                |shadow| {
                    div()
                        .absolute()
                        .left(px(shadow_width.mul_add(-0.5, rotated_width * 0.5)))
                        .top(px(shadow_height.mul_add(-0.5, box_height * 0.5)))
                        .child(cards::TiltedImage {
                            source: shadow.clone(),
                            degrees: angle,
                            width: shadow_width,
                            height: shadow_height,
                        })
                        .into_any_element()
                },
            );
            let face = source.as_ref().map_or_else(
                || div().w(px(width)).h(px(height)).into_any_element(),
                |source| {
                    div()
                        .absolute()
                        .left(px((rotated_width - width) * 0.5))
                        .top(px((box_height - height) * 0.5))
                        .child(cards::TiltedImage {
                            source: source.clone(),
                            degrees: angle,
                            width,
                            height,
                        })
                        .into_any_element()
                },
            );
            tile.w(px(rotated_width)).h(px(box_height)).child(shadow_face).child(face)
        },
    )
}

// no test_usage necessary
