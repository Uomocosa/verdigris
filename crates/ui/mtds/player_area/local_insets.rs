use crate::layout;
use crate::views::{
    AVATAR_HAND_GAP, AVATAR_SIZE, HAND_CARD_HEIGHT, HAND_CARD_VISIBLE_FRACTION, HAND_FAN_EDGE_DROP,
    LIFE_PLATE_OVERHANG,
};

pub fn local_insets(layout: &layout::BoardLayout) -> (f32, f32, f32) {
    let pile_bottom = if layout.orientation == layout::Orientation::Portrait {
        AVATAR_SIZE + 200.0
    } else {
        8.0
    };
    let fan_drop =
        (-HAND_CARD_HEIGHT).mul_add(1.0 - HAND_CARD_VISIBLE_FRACTION, -HAND_FAN_EDGE_DROP);
    let avatar_bottom = HAND_CARD_HEIGHT.mul_add(
        HAND_CARD_VISIBLE_FRACTION,
        LIFE_PLATE_OVERHANG + AVATAR_HAND_GAP,
    );
    (pile_bottom, fan_drop, avatar_bottom)
}

#[cfg(test)]
mod tests {
    use crate::layout;

    use super::local_insets;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let (pile_bottom, fan_drop, avatar_bottom) = local_insets(&layout);
        assert_eq!(pile_bottom, 8.0);
        assert!((fan_drop + 96.5).abs() < 0.001);
        assert!((avatar_bottom - 137.5).abs() < 0.001);
    }
}
