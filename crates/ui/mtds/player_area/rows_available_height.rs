use crate::layout;
use crate::views::{self, PlayerArea};

pub fn rows_available_height(
    area: &PlayerArea,
    layout: &layout::BoardLayout,
    viewport_height: f32,
) -> f32 {
    let chrome = match layout.orientation {
        layout::Orientation::Landscape => 80.0,
        layout::Orientation::Portrait => 100.0,
    };
    let half_share = ((viewport_height - chrome) / 2.0).max(1.0);
    let slider = if area.hand.len() > layout.hand_visible_max {
        26.0
    } else {
        0.0
    };
    let fan_block = views::HAND_CARD_HEIGHT + views::HAND_FAN_EDGE_DROP + 26.0 + slider;
    (if area.is_opponent {
        half_share - (layout.pile_height + 28.0)
    } else {
        match layout.orientation {
            layout::Orientation::Landscape => half_share - fan_block.max(layout.pile_height + 56.0),
            layout::Orientation::Portrait => half_share - (layout.pile_height + 34.0 + fan_block),
        }
    })
    .max(1.0)
}

#[cfg(test)]
mod tests {
    use crate::layout;
    use crate::testing;

    use super::rows_available_height;

    #[test]
    fn test_usage() {
        let snapshot =
            testing::player_snapshot_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let area = testing::player_area_for_preview(&snapshot);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        assert_eq!(rows_available_height(&area, &layout, 800.0), 114.0);
        let mut opponent = testing::player_area_for_preview(&snapshot);
        opponent.is_opponent = true;
        assert_eq!(rows_available_height(&opponent, &layout, 800.0), 262.0);
    }
}
