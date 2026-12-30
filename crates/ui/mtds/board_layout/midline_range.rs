use crate::layout;

pub fn midline_range(layout: &layout::BoardLayout) -> (f32, f32) {
    let (centre_design, left_distance, right_distance) = match layout.orientation {
        layout::Orientation::Landscape => (
            layout::BOARD_CENTRE_X,
            layout::MIDLINE_CENTRE_LEFT_DISTANCE,
            layout::MIDLINE_CENTRE_RIGHT_DISTANCE,
        ),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_BOARD_CENTRE_X,
            layout::PORTRAIT_MIDLINE_CENTRE_LEFT_DISTANCE,
            layout::PORTRAIT_MIDLINE_CENTRE_RIGHT_DISTANCE,
        ),
    };
    let centre = layout
        .point(
            centre_design,
            0.0,
            layout::HorizontalAnchor::Centre,
            layout::VerticalAnchor::Top,
        )
        .x;
    (
        left_distance.mul_add(-layout.scale, centre),
        right_distance.mul_add(layout.scale, centre),
    )
}

#[cfg(test)]
mod tests {
    use super::midline_range;
    use crate::layout::BoardLayout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        assert_eq!(midline_range(&layout), (250.0, 1010.0));
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        assert_eq!(midline_range(&portrait), (60.0, 560.0));
        let wide = BoardLayout::from_viewport(1920.0, 1080.0);
        assert_eq!(midline_range(&wide), (433.5, 1459.5));
    }
}
