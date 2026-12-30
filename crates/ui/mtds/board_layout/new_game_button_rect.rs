use crate::layout;

pub fn new_game_button_rect(layout: &layout::BoardLayout) -> layout::Rect {
    let (design_y, vertical) = match layout.orientation {
        layout::Orientation::Landscape => (layout::MIDLINE_Y, layout::VerticalAnchor::Centre),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_MIDLINE_BUTTON_Y,
            layout::VerticalAnchor::Top,
        ),
    };
    let placed_point = layout.point(
        layout::NEW_GAME_BUTTON_X,
        design_y,
        layout::HorizontalAnchor::Left,
        vertical,
    );
    let button_height = layout::MIDLINE_BUTTON_HEIGHT * layout.scale;
    let top = match layout.orientation {
        layout::Orientation::Landscape => button_height.mul_add(-0.5, placed_point.y),
        layout::Orientation::Portrait => placed_point.y,
    };
    layout::Rect {
        x: placed_point.x,
        y: top,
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
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        let rect = new_game_button_rect(&portrait);
        assert_eq!((rect.x, rect.y), (62.0, 340.0));
    }
}
