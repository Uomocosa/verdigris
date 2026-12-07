use gpui::{
    AnyElement, BoxShadow, FontWeight, IntoElement, ParentElement, Styled, div, linear_color_stop,
    linear_gradient, px, rgb, rgba,
};

use crate::views::{
    AVATAR_SIZE, CARD_SHADOW, GOLD_RIM, LIFE_PLATE_HEIGHT, LIFE_PLATE_OVERHANG, LIFE_PLATE_WIDTH,
    PLATE_BACKGROUND, PLAYER_ONE_SHADE, PLAYER_ONE_TINT, PLAYER_TWO_SHADE, PLAYER_TWO_TINT,
    PlayerArea,
};

pub fn avatar(area: &PlayerArea) -> AnyElement {
    let (tint, shade) = if area.is_opponent {
        (rgb(PLAYER_TWO_TINT), rgb(PLAYER_TWO_SHADE))
    } else {
        (rgb(PLAYER_ONE_TINT), rgb(PLAYER_ONE_SHADE))
    };
    let initial = area.label.split_whitespace().last().map_or("P", |part| part);
    let plate = div()
        .absolute()
        .left(px((AVATAR_SIZE - LIFE_PLATE_WIDTH) * 0.5))
        .bottom(px(-LIFE_PLATE_OVERHANG))
        .w(px(LIFE_PLATE_WIDTH))
        .h(px(LIFE_PLATE_HEIGHT))
        .rounded(px(10.0))
        .bg(rgba(PLATE_BACKGROUND))
        .border_1()
        .border_color(rgba(GOLD_RIM))
        .flex()
        .items_center()
        .justify_center()
        .text_color(rgb(0x00ff_ffff))
        .text_xl()
        .font_weight(FontWeight::BOLD)
        .child(format!("{}", area.life));
    div()
        .relative()
        .w(px(AVATAR_SIZE))
        .h(px(AVATAR_SIZE))
        .rounded(px(AVATAR_SIZE * 0.5))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(tint, 0.0),
            linear_color_stop(shade, 1.0),
        ))
        .shadow(vec![
            BoxShadow::new(px(0.0), px(6.0), rgba(CARD_SHADOW).into()).blur_radius(px(14.0)),
        ])
        .flex()
        .items_center()
        .justify_center()
        .text_color(rgb(0x00ff_ffff))
        .text_3xl()
        .font_weight(FontWeight::BOLD)
        .child(initial.to_owned())
        .child(plate)
        .into_any_element()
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
        assert_eq!(area.label, "Player 1");
    }
}
