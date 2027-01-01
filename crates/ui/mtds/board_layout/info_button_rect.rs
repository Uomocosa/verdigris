use crate::layout;

pub fn info_button_rect(layout: &layout::BoardLayout) -> layout::Rect {
    let side = match layout.orientation {
        layout::Orientation::Landscape => layout::MIDLINE_BUTTON_HEIGHT * layout.scale,
        layout::Orientation::Portrait => layout::PORTRAIT_MIDLINE_BUTTON_HEIGHT * layout.scale,
    };
    let (design_y, vertical) = match layout.orientation {
        layout::Orientation::Landscape => (layout::MIDLINE_Y, layout::VerticalAnchor::Centre),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_MIDLINE_BUTTON_Y,
            layout::VerticalAnchor::Top,
        ),
    };
    let placed_point = layout.point(
        layout::INFO_BUTTON_X,
        design_y,
        layout::HorizontalAnchor::Left,
        vertical,
    );
    let top = match layout.orientation {
        layout::Orientation::Landscape => side.mul_add(-0.5, placed_point.y),
        layout::Orientation::Portrait => placed_point.y,
    };
    layout::Rect {
        x: placed_point.x,
        y: top,
        width: side,
        height: side,
    }
}

#[cfg(test)]
mod tests {
    use super::info_button_rect;
    use crate::layout::BoardLayout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let rect = info_button_rect(&layout);
        assert_eq!(
            (rect.x, rect.height.mul_add(0.5, rect.y), rect.width),
            (28.0, 301.0, 26.0)
        );
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        let rect = info_button_rect(&portrait);
        assert_eq!(
            (rect.x, rect.y, rect.width, rect.height),
            (28.0, 340.0, 86.0, 86.0)
        );
        let phone = BoardLayout::from_viewport(390.0, 844.0);
        let rect = info_button_rect(&phone);
        assert!(
            rect.height >= 40.0,
            "the portrait info button is at least 40px: {rect:?}"
        );
    }
}
