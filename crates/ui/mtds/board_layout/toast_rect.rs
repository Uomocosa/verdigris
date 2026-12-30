use crate::layout;

pub fn toast_rect(layout: &layout::BoardLayout) -> layout::Rect {
    let (design_x, design_y, horizontal, width_design) = match layout.orientation {
        layout::Orientation::Landscape => (
            layout::RIGHT_COLUMN_X,
            layout::TOAST_BOTTOM_Y,
            layout::HorizontalAnchor::Right,
            layout::RIGHT_COLUMN_WIDTH,
        ),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_PROMPT_X,
            layout::PORTRAIT_PROMPT_BOTTOM_Y - 46.0,
            layout::HorizontalAnchor::Centre,
            layout::PORTRAIT_PROMPT_WIDTH,
        ),
    };
    let placed_point = layout.point(
        design_x,
        design_y,
        horizontal,
        layout::VerticalAnchor::Bottom,
    );
    let height = layout::TOAST_TEXT_HEIGHT * layout.scale;
    layout::Rect {
        x: placed_point.x,
        y: height.mul_add(-1.0, placed_point.y),
        width: width_design * layout.scale,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::toast_rect;
    use crate::layout::BoardLayout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let rect = toast_rect(&layout);
        assert_eq!(
            (rect.x, rect.y, rect.width, rect.height),
            (1062.0, 492.0, 194.0, 40.0)
        );
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        let rect = toast_rect(&portrait);
        assert_eq!(
            (rect.x, rect.y, rect.width, rect.height),
            (70.0, 480.0, 480.0, 40.0)
        );
    }
}
