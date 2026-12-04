use crate::layout;
use crate::views;

pub fn rows_available_height(
    area: &views::PlayerArea,
    layout: &layout::BoardLayout,
    viewport_height: f32,
) -> f32 {
    let field_span_from_seam = viewport_height.mul_add(0.5, -layout::BATTLEFIELD_SEAM_GAP);
    if area.is_opponent {
        let seat_bottom =
            views::OPPONENT_SEAT_TOP + views::AVATAR_SIZE + views::LIFE_PLATE_OVERHANG;
        (field_span_from_seam - seat_bottom - views::AVATAR_FIELD_CLEARANCE).max(1.0)
    } else {
        let (_, _, avatar_bottom) = views::PlayerArea::local_insets(layout);
        (field_span_from_seam - avatar_bottom - views::AVATAR_SIZE - views::AVATAR_FIELD_CLEARANCE)
            .max(1.0)
    }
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
        assert_eq!(rows_available_height(&area, &layout, 800.0), 150.5);
        let mut opponent = testing::player_area_for_preview(&snapshot);
        opponent.is_opponent = true;
        assert_eq!(rows_available_height(&opponent, &layout, 800.0), 272.0);
        let portrait = layout::BoardLayout::from_viewport(800.0, 1280.0);
        assert_eq!(rows_available_height(&area, &portrait, 1280.0), 390.5);
        assert_eq!(rows_available_height(&opponent, &portrait, 1280.0), 512.0);
    }
}
