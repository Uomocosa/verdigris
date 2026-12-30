use std::sync::Arc;

use gpui::{
    AnyElement, BoxShadow, FontFeatures, FontWeight, IntoElement, ParentElement, Styled, div,
    linear_color_stop, linear_gradient, px, rgb, rgba,
};

use crate::BoardMotion;
use crate::PULSE_STEP_MS;
use crate::constants;
use crate::layout;
use crate::views::{
    AVATAR_RING_FROM, AVATAR_RING_TO, BUTTON_SHADOW, LIFE_PLATE_FROM, LIFE_PLATE_TO,
    PLAYER_ONE_SHADE, PLAYER_ONE_TINT, PLAYER_TWO_SHADE, PLAYER_TWO_TINT, PlayerArea,
};

const DISC_SIZE: f32 = 74.0;

pub fn avatar(area: &PlayerArea) -> AnyElement {
    let scale = area.layout.scale;
    let size = layout::AVATAR_SIZE_DESIGN * area.layout.scale;
    let disc = DISC_SIZE * scale;
    let (tint, shade) = if area.is_opponent {
        (rgb(PLAYER_TWO_TINT), rgb(PLAYER_TWO_SHADE))
    } else {
        (rgb(PLAYER_ONE_TINT), rgb(PLAYER_ONE_SHADE))
    };
    let life_text = PlayerArea::life_text(area);
    let pulse_strength = if area.has_priority {
        let stepped =
            area.pulse_elapsed_ms.saturating_sub(area.pulse_elapsed_ms.rem_euclid(PULSE_STEP_MS));
        BoardMotion::pulse_strength(stepped)
    } else {
        1.0
    };
    let plate = div()
        .absolute()
        .left(px(
            layout::LIFE_PLATE_WIDTH_DESIGN.mul_add(-0.5 * scale, size * 0.5)
        ))
        .top(px(layout::LIFE_PLATE_TOP_DESIGN * scale))
        .w(px(layout::LIFE_PLATE_WIDTH_DESIGN * scale))
        .h(px(layout::LIFE_PLATE_HEIGHT_DESIGN * scale))
        .rounded(px(11.0 * scale))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(rgb(LIFE_PLATE_FROM), 0.0),
            linear_color_stop(rgb(LIFE_PLATE_TO), 1.0),
        ))
        .border(px(2.0 * scale))
        .border_color(rgb(constants::BRASS))
        .shadow(vec![
            BoxShadow::new(px(0.0), px(2.0 * scale), rgba(BUTTON_SHADOW).into())
                .blur_radius(px(6.0 * scale)),
        ])
        .flex()
        .items_center()
        .justify_center()
        .font_family("Alegreya")
        .font_features(FontFeatures(Arc::new(vec![("lnum".to_owned(), 1)])))
        .text_color(rgb(0x00ff_ffff))
        .text_size(px(PlayerArea::life_text_size(area.life, scale)))
        .font_weight(FontWeight::EXTRA_BOLD)
        .child(life_text);
    let inside = div()
        .relative()
        .w(px(disc))
        .h(px(disc))
        .rounded(px(disc * 0.5))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(tint, 0.0),
            linear_color_stop(shade, 1.0),
        ))
        .shadow(vec![
            BoxShadow::new(px(0.0), px(3.0 * scale), rgba(0x0000_00aa).into())
                .blur_radius(px(8.0 * scale))
                .inset(),
        ])
        .child(PlayerArea::person_outline(scale));
    let root = div()
        .relative()
        .w(px(size))
        .h(px(size))
        .rounded(px(size * 0.5))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(rgb(AVATAR_RING_FROM), 0.0),
            linear_color_stop(rgb(AVATAR_RING_TO), 1.0),
        ))
        .shadow(PlayerArea::avatar_shadows(
            area.has_priority,
            scale,
            pulse_strength,
        ))
        .flex()
        .items_center()
        .justify_center()
        .child(inside)
        .child(plate);
    root.into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::testing;

    use super::avatar;

    #[test]
    fn test_usage() {
        let snapshot =
            testing::player_snapshot_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let area = testing::player_area_for_preview(&snapshot);
        avatar(&area);
        assert_eq!(area.life, 20);
    }
}
