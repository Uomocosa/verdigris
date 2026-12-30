use crate::layout;

pub fn main_button_rect(layout: &layout::BoardLayout) -> layout::Rect {
    let (design_x, design_y, width_design, height_design) = match layout.orientation {
        layout::Orientation::Landscape => (
            layout::RIGHT_COLUMN_X,
            layout::MAIN_BUTTON_Y,
            layout::RIGHT_COLUMN_WIDTH,
            layout::MAIN_BUTTON_HEIGHT,
        ),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_MAIN_BUTTON_X,
            layout::PORTRAIT_MAIN_BUTTON_Y,
            layout::PORTRAIT_MAIN_BUTTON_WIDTH,
            layout::PORTRAIT_MAIN_BUTTON_HEIGHT,
        ),
    };
    let placed_point = layout.point(
        design_x,
        design_y,
        layout::HorizontalAnchor::Right,
        layout::VerticalAnchor::Bottom,
    );
    layout::Rect {
        x: placed_point.x,
        y: placed_point.y,
        width: width_design * layout.scale,
        height: height_design * layout.scale,
    }
}

#[cfg(test)]
mod tests {
    use super::main_button_rect;
    use crate::layout::BoardLayout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let rect = main_button_rect(&layout);
        assert_eq!(
            (rect.x, rect.y, rect.width, rect.height),
            (1062.0, 642.0, 194.0, 50.0)
        );
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        let rect = main_button_rect(&portrait);
        assert_eq!(
            (rect.x, rect.y, rect.width, rect.height),
            (592.0, 902.0, 180.0, 66.0)
        );
    }
}
