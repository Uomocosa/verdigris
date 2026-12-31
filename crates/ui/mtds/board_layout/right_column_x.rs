use crate::layout;

pub fn right_column_x(layout: &layout::BoardLayout) -> f32 {
    let design_x = match layout.orientation {
        layout::Orientation::Landscape => layout::RIGHT_COLUMN_X,
        layout::Orientation::Portrait => layout::PORTRAIT_MAIN_BUTTON_X,
    };
    layout
        .point(
            design_x,
            0.0,
            layout::HorizontalAnchor::Right,
            layout::VerticalAnchor::Top,
        )
        .x
}

#[cfg(test)]
mod tests {
    use super::right_column_x;
    use crate::layout::BoardLayout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        assert_eq!(right_column_x(&layout), 1062.0);
        let wide = BoardLayout::from_viewport(1920.0, 1080.0);
        assert!(
            (194.0_f32.mul_add(wide.scale, right_column_x(&wide))
                - 24.0_f32.mul_add(-wide.scale, 1920.0))
            .abs()
                < 0.01
        );
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        assert_eq!(right_column_x(&portrait), 632.0);
    }
}
