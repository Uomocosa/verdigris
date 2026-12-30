use crate::layout;

pub fn toast_rect(layout: &layout::BoardLayout) -> layout::Rect {
    let placed_point = layout.point(
        layout::RIGHT_COLUMN_X,
        layout::TOAST_BOTTOM_Y,
        layout::HorizontalAnchor::Right,
        layout::VerticalAnchor::Bottom,
    );
    let height = layout::TOAST_TEXT_HEIGHT * layout.scale;
    layout::Rect {
        x: placed_point.x,
        y: height.mul_add(-1.0, placed_point.y),
        width: layout::RIGHT_COLUMN_WIDTH * layout.scale,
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
    }
}
