use crate::CardVisibility;
use crate::layout;
use crate::views::{
    AVATAR_FAN_CENTRE_OFFSET, AVATAR_SIDE_CLEARANCE, AVATAR_SIZE, CARD_ASPECT, HAND_CARD_HEIGHT,
    HAND_FAN_HOVER_SCALE, HandFan, PILE_STACK_LARGE, PILE_STACK_OFFSET, PlayerArea,
};

pub fn local_avatar_insets(
    area: &PlayerArea,
    layout: &layout::BoardLayout,
    viewport_width: f32,
) -> (f32, f32) {
    let shown = area.hand.iter().filter(|card| card.visibility != CardVisibility::Hidden).count();
    let visible = shown.min(layout.hand_visible_max);
    let stride = HandFan::stride(visible, layout.fan_width);
    let card_width = HAND_CARD_HEIGHT * CARD_ASPECT;
    let gaps = HandFan::scalar_count(visible.saturating_sub(1));
    let fan_origin = (layout.fan_width - stride.mul_add(gaps, card_width)) * 0.5;
    let leftmost_card_left = (viewport_width - layout.fan_width).mul_add(0.5, fan_origin);
    let hover_expansion = card_width * (HAND_FAN_HOVER_SCALE - 1.0) * 0.5;
    let clear_offset = AVATAR_SIZE
        .mul_add(0.5, hover_expansion + AVATAR_SIDE_CLEARANCE)
        .max(AVATAR_FAN_CENTRE_OFFSET);
    let avatar_left = AVATAR_SIZE.mul_add(-0.5, leftmost_card_left - clear_offset);
    let pile_width = layout.pile_height.mul_add(
        CARD_ASPECT,
        PILE_STACK_OFFSET * HandFan::scalar_count(PILE_STACK_LARGE),
    );
    let fan_shift = (8.0 + pile_width + AVATAR_SIDE_CLEARANCE - avatar_left).max(0.0);
    (avatar_left + fan_shift, fan_shift)
}

#[cfg(test)]
mod tests {
    use crate::layout;
    use crate::testing;
    use crate::testing::PlayerAreaPreviewState;
    use crate::views::{
        AVATAR_FAN_CENTRE_OFFSET, AVATAR_SIDE_CLEARANCE, AVATAR_SIZE, CARD_ASPECT,
        HAND_CARD_HEIGHT, PILE_STACK_OFFSET,
    };

    use super::local_avatar_insets;

    #[test]
    fn test_usage() {
        let snapshot = testing::player_snapshot_for_preview(PlayerAreaPreviewState::OpeningSeat);
        let area = testing::player_area_for_preview(&snapshot);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let (avatar_left, fan_shift) = local_avatar_insets(&area, &layout, 1280.0);
        assert!((avatar_left - 250.55).abs() < 0.02);
        assert_eq!(fan_shift, 0.0);
        let card_width = HAND_CARD_HEIGHT * CARD_ASPECT;
        let hover_expansion = card_width * 0.125 * 0.5;
        let clear_offset = AVATAR_SIZE
            .mul_add(0.5, hover_expansion + AVATAR_SIDE_CLEARANCE)
            .max(AVATAR_FAN_CENTRE_OFFSET);
        let card_left = AVATAR_SIZE.mul_add(0.5, avatar_left + clear_offset) + fan_shift;
        let hovered_left = (card_width * 0.125).mul_add(-0.5, card_left);
        assert!(avatar_left + AVATAR_SIZE + AVATAR_SIDE_CLEARANCE <= hovered_left + 0.001);
        let narrow_layout = layout::BoardLayout::from_viewport(700.0, 800.0);
        let narrow = local_avatar_insets(&area, &narrow_layout, 700.0);
        assert!(narrow.1 > 0.0);
        assert!(narrow.0 > PILE_STACK_OFFSET.mul_add(4.0, layout.pile_height * CARD_ASPECT));
    }
}
