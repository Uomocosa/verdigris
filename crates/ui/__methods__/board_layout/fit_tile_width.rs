use crate::layout;

pub fn fit_tile_width(
    layout: &layout::BoardLayout,
    slots_in_row: usize,
    available_width: f32,
) -> f32 {
    let slots = f32::from(u16::try_from(slots_in_row).unwrap_or(u16::MAX));
    let ideal = if slots == 0.0 {
        layout.field_tile_width
    } else {
        available_width / slots
    };
    ideal.min(layout.field_tile_width).max(layout::MIN_FIELD_TILE_WIDTH)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::fit_tile_width;
    use crate::layout;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        assert_eq!(fit_tile_width(&layout, 4, 800.0), 104.0);
    }

    #[rstest]
    #[case(4, 800.0, 104.0)]
    #[case(10, 900.0, 90.0)]
    #[case(8, 400.0, 56.0)]
    #[case(2, 100.0, 56.0)]
    #[case(0, 800.0, 104.0)]
    fn fit_tile_width_shrinks_and_clamps(
        #[case] slots_in_row: usize,
        #[case] available_width: f32,
        #[case] expected: f32,
    ) {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        assert_eq!(
            fit_tile_width(&layout, slots_in_row, available_width),
            expected
        );
    }
}
