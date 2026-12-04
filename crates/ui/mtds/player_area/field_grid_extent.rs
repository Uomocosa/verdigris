use crate::layout;
use crate::views;

pub fn field_grid_extent(area: &views::PlayerArea, layout: &layout::BoardLayout) -> (usize, usize) {
    let shown = area.shown_field_rows(layout);
    let widest = shown.iter().map(Vec::len).max().unwrap_or(0);
    (widest, shown.len())
}

#[cfg(test)]
mod tests {
    use crate::layout;
    use crate::testing;

    use super::field_grid_extent;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot =
            testing::player_snapshot_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let area = testing::player_area_for_preview(&snapshot);
        assert_eq!(field_grid_extent(&area, &layout), (0, 0));
    }

    #[test]
    fn tapped_creature_spans_one_row_with_one_slot() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot = testing::player_snapshot_for_preview(
            testing::PlayerAreaPreviewState::DamagedSeatWithTappedCreature,
        );
        let area = testing::player_area_for_preview(&snapshot);
        assert_eq!(field_grid_extent(&area, &layout), (1, 1));
    }
}
