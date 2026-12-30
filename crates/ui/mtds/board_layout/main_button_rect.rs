use crate::layout;

pub fn main_button_rect(layout: &layout::BoardLayout) -> layout::Rect {
    let placed_point = layout.point(
        layout::RIGHT_COLUMN_X,
        layout::MAIN_BUTTON_Y,
        layout::HorizontalAnchor::Right,
        layout::VerticalAnchor::Bottom,
    );
    layout::Rect {
        x: placed_point.x,
        y: placed_point.y,
        width: layout::RIGHT_COLUMN_WIDTH * layout.scale,
        height: layout::MAIN_BUTTON_HEIGHT * layout.scale,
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
    }
}
