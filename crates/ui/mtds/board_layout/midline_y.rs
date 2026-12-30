use crate::layout;

pub fn midline_y(layout: &layout::BoardLayout) -> f32 {
    let design_y = match layout.orientation {
        layout::Orientation::Landscape => layout::MIDLINE_Y,
        layout::Orientation::Portrait => layout::PORTRAIT_MIDLINE_Y,
    };
    layout
        .point(
            0.0,
            design_y,
            layout::HorizontalAnchor::Left,
            layout::VerticalAnchor::Centre,
        )
        .y
}

#[cfg(test)]
mod tests {
    use super::midline_y;
    use crate::layout::BoardLayout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        assert_eq!(midline_y(&layout), 301.0);
        let midway = (164.0 + 126.5 + 312.0) * 0.5;
        assert!((midline_y(&layout) - midway).abs() < 1.0);
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        assert_eq!(midline_y(&portrait), 444.0);
        let portrait_midway = (186.0 + 123.2 + 578.0) * 0.5;
        assert!((midline_y(&portrait) - portrait_midway).abs() < 1.0);
    }
}
