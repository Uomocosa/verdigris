use crate::layout;

pub fn new_game_button_rect(layout: &layout::BoardLayout) -> layout::Rect {
    let placed_point = layout.point(
        layout::NEW_GAME_BUTTON_X,
        layout::MIDLINE_Y,
        layout::HorizontalAnchor::Left,
        layout::VerticalAnchor::Centre,
    );
    layout::Rect {
        x: placed_point.x,
        y: (layout::MIDLINE_BUTTON_HEIGHT * layout.scale).mul_add(-0.5, placed_point.y),
        width: layout::NEW_GAME_BUTTON_WIDTH * layout.scale,
        height: layout::MIDLINE_BUTTON_HEIGHT * layout.scale,
    }
}

#[cfg(test)]
mod tests {
    use super::new_game_button_rect;
    use crate::layout::BoardLayout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let rect = new_game_button_rect(&layout);
        assert_eq!(
            (
                rect.x,
                rect.height.mul_add(0.5, rect.y),
                rect.width,
                rect.height
            ),
            (62.0, 301.0, 110.0, 26.0)
        );
    }
}
