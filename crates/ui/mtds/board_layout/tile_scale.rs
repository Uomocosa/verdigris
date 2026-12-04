use crate::layout;

pub fn tile_scale(
    layout: &layout::BoardLayout,
    slots_in_row: usize,
    row_count: usize,
    available_width: f32,
    available_height: f32,
) -> f32 {
    let max = match layout.orientation {
        layout::Orientation::Landscape => layout::LANDSCAPE_MAX_TILE_SCALE,
        layout::Orientation::Portrait => layout::MAX_TILE_SCALE,
    };
    let slots = f32::from(u16::try_from(slots_in_row).unwrap_or(u16::MAX));
    let rows = f32::from(u16::try_from(row_count).unwrap_or(u16::MAX));
    let per_slot = if slots == 0.0 {
        layout::PREFERRED_FIELD_TILE_WIDTH
    } else {
        layout::FIELD_TILE_GAP.mul_add(-(slots - 1.0), available_width) / slots
    };
    let per_row = if rows == 0.0 {
        layout::PREFERRED_FIELD_TILE_HEIGHT
    } else {
        layout::FIELD_ROW_GAP.mul_add(-(rows - 1.0), available_height) / rows
    };
    (per_slot / layout::PREFERRED_FIELD_TILE_WIDTH)
        .min(per_row / layout::PREFERRED_FIELD_TILE_HEIGHT)
        .clamp(layout::MIN_TILE_SCALE, max)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::tile_scale;
    use crate::layout;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        assert_eq!(
            tile_scale(&layout, 4, 2, 800.0, 400.0),
            layout::LANDSCAPE_MAX_TILE_SCALE
        );
    }

    #[rstest]
    #[case(12, 2, 780.0, 400.0, 0.5)]
    #[case(2, 2, 1216.0, 120.0, 0.52)]
    #[case(2, 4, 1216.0, 200.0, 0.5)]
    #[case(2, 1, 1216.0, 300.0, layout::LANDSCAPE_MAX_TILE_SCALE)]
    #[case(0, 0, 800.0, 400.0, 1.0)]
    #[case(2, 1, 50.0, 20.0, 0.5)]
    #[case(2, 2, 1216.0, 262.0, 1.2)]
    #[case(2, 3, 1216.0, 262.0, 0.7667)]
    #[case(12, 2, 1216.0, 262.0, 0.8212)]
    fn tile_scale_fits_width_and_height(
        #[case] slots_in_row: usize,
        #[case] row_count: usize,
        #[case] available_width: f32,
        #[case] available_height: f32,
        #[case] expected: f32,
    ) {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        assert!(
            (tile_scale(
                &layout,
                slots_in_row,
                row_count,
                available_width,
                available_height
            ) - expected)
                .abs()
                < 0.001
        );
    }

    #[test]
    fn tile_scale_grows_in_portrait_up_to_the_max() {
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        assert_eq!(
            tile_scale(&layout, 2, 1, 736.0, 400.0),
            layout::MAX_TILE_SCALE
        );
    }
}
