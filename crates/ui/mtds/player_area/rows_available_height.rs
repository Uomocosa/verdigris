use crate::layout;
use crate::views;

pub fn rows_available_height(area: &views::PlayerArea, viewport_height: f32) -> f32 {
    let field_span_from_seam = viewport_height.mul_add(0.5, -layout::BATTLEFIELD_SEAM_GAP);
    if area.is_opponent {
        let seat_bottom =
            views::OPPONENT_SEAT_TOP + views::AVATAR_SIZE + views::LIFE_PLATE_OVERHANG;
        (field_span_from_seam - seat_bottom - views::AVATAR_FIELD_CLEARANCE).max(1.0)
    } else {
        let fan_visible_top = views::HAND_CARD_HEIGHT * views::HAND_CARD_VISIBLE_FRACTION;
        (field_span_from_seam - fan_visible_top - views::AVATAR_FIELD_CLEARANCE).max(1.0)
    }
}

#[cfg(test)]
mod tests {
    use crate::testing;

    use super::rows_available_height;

    #[test]
    fn test_usage() {
        let snapshot =
            testing::player_snapshot_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let area = testing::player_area_for_preview(&snapshot);
        assert_eq!(rows_available_height(&area, 800.0), 236.5);
        let mut opponent = testing::player_area_for_preview(&snapshot);
        opponent.is_opponent = true;
        assert_eq!(rows_available_height(&opponent, 800.0), 272.0);
        assert_eq!(rows_available_height(&area, 1280.0), 476.5);
        assert_eq!(rows_available_height(&opponent, 1280.0), 512.0);
    }
}
