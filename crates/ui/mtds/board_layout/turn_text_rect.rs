use crate::layout;

pub fn turn_text_rect(layout: &layout::BoardLayout) -> layout::Rect {
    let placed_point = layout.point(
        layout::RIGHT_COLUMN_X,
        layout::TURN_TEXT_Y,
        layout::HorizontalAnchor::Right,
        layout::VerticalAnchor::Bottom,
    );
    layout::Rect {
        x: placed_point.x,
        y: placed_point.y,
        width: layout::RIGHT_COLUMN_WIDTH * layout.scale,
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
    }
}
