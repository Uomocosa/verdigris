use gpui::{
    AnimationExt, App, ClickEvent, InteractiveElement as _, IntoElement, ParentElement as _,
    SpringAnimation, SpringConfig, StatefulInteractiveElement as _, Styled, Window, div, px,
};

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
    let corner = cards::BattlefieldCard::corner_radius(width);
    let scale_factor = window.scale_factor();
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
            let visual = cards::BattlefieldCard::visual(
                &card,
                width,
                height,
                width,
                angle,
                &images,
                scale_factor,
            );
            tile.w(px(rotated_width)).h(px(box_height)).child(visual)
        },
    )
}

// no test_usage necessary
