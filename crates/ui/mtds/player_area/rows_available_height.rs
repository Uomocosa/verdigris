use crate::layout;
use crate::views;

pub fn rows_available_height(
    area: &views::PlayerArea,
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
    (half_share - (layout.pile_height + 28.0 + slider)).max(1.0)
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
        assert_eq!(rows_available_height(&area, &layout, 800.0), 262.0);
        let mut opponent = testing::player_area_for_preview(&snapshot);
        opponent.is_opponent = true;
        assert_eq!(rows_available_height(&opponent, &layout, 800.0), 262.0);
    }
}
