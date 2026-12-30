use crate::layout;

pub fn attack_button_rect(layout: &layout::BoardLayout) -> layout::Rect {
    let placed_point = layout.point(
        layout::RIGHT_COLUMN_X,
        layout::ATTACK_BUTTON_Y,
        layout::HorizontalAnchor::Right,
        layout::VerticalAnchor::Bottom,
    );
    layout::Rect {
        x: placed_point.x,
        y: placed_point.y,
        width: layout::RIGHT_COLUMN_WIDTH * layout.scale,
        height: layout::QUIET_BUTTON_HEIGHT * layout.scale,
    }
}

#[cfg(test)]
mod tests {
    use super::attack_button_rect;
    use crate::layout::BoardLayout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let rect = attack_button_rect(&layout);
        assert_eq!(
            (rect.x, rect.y, rect.width, rect.height),
            (1062.0, 736.0, 194.0, 30.0)
        );
    }
}
