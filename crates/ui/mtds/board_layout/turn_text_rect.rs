use crate::layout;

pub fn turn_text_rect(layout: &layout::BoardLayout) -> layout::Rect {
    let (design_x, design_y, horizontal, width_design) = match layout.orientation {
        layout::Orientation::Landscape => (
            layout::RIGHT_COLUMN_X,
            layout::TURN_TEXT_Y,
            layout::HorizontalAnchor::Right,
            layout::RIGHT_COLUMN_WIDTH,
        ),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_TURN_X,
            layout::PORTRAIT_TURN_TEXT_Y,
            layout::HorizontalAnchor::Centre,
            layout::PORTRAIT_TURN_WIDTH,
        ),
    };
    let placed_point = layout.point(
        design_x,
        design_y,
        horizontal,
        layout::VerticalAnchor::Bottom,
    );
    layout::Rect {
        x: placed_point.x,
        y: placed_point.y,
        width: width_design * layout.scale,
        height: layout::TURN_TEXT_HEIGHT * layout.scale,
    }
}

#[cfg(test)]
mod tests {
    use super::turn_text_rect;
    use crate::layout::BoardLayout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let rect = turn_text_rect(&layout);
        assert_eq!(
            (rect.x, rect.y, rect.width, rect.height),
            (1062.0, 616.0, 194.0, 20.0)
        );
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        let rect = turn_text_rect(&portrait);
        assert_eq!(
            (rect.x, rect.y, rect.width, rect.height),
            (206.0, 944.0, 200.0, 20.0)
        );
    }
}
