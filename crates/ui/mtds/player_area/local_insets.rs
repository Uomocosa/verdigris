use crate::layout;
use crate::views::{AVATAR_SIZE, HAND_CARD_HEIGHT, HAND_CARD_VISIBLE_FRACTION, HAND_FAN_EDGE_DROP};

pub fn local_insets(layout: &layout::BoardLayout) -> (f32, f32) {
    let pile_bottom = if layout.orientation == layout::Orientation::Portrait {
        AVATAR_SIZE + 200.0
    } else {
        8.0
    };
    let fan_drop =
        (-HAND_CARD_HEIGHT).mul_add(1.0 - HAND_CARD_VISIBLE_FRACTION, -HAND_FAN_EDGE_DROP);
    (pile_bottom, fan_drop)
}

#[cfg(test)]
mod tests {
    use crate::layout;

    use super::local_insets;

    #[test]
    fn test_usage() {
        let landscape = local_insets(&layout::BoardLayout::from_viewport(1280.0, 800.0));
        assert_eq!(landscape.0, 8.0);
        assert!((landscape.1 + 96.5).abs() < 0.001);
        let portrait = local_insets(&layout::BoardLayout::from_viewport(800.0, 1280.0));
        assert_eq!(portrait.0, 272.0);
        assert_eq!(portrait.1, landscape.1);
    }
}
