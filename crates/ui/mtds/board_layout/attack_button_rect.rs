use crate::layout;

pub fn attack_button_rect(layout: &layout::BoardLayout) -> layout::Rect {
    let (design_x, design_y, horizontal, width_design) = match layout.orientation {
        layout::Orientation::Landscape => (
            layout::RIGHT_COLUMN_X,
            layout::ATTACK_BUTTON_Y,
            layout::HorizontalAnchor::Right,
            layout::RIGHT_COLUMN_WIDTH,
        ),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_QUIET_BUTTON_X,
            layout::PORTRAIT_ATTACK_BUTTON_Y,
            layout::HorizontalAnchor::Centre,
            layout::PORTRAIT_QUIET_BUTTON_WIDTH,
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
        height: (match layout.orientation {
            layout::Orientation::Landscape => layout::QUIET_BUTTON_HEIGHT,
            layout::Orientation::Portrait => layout::PORTRAIT_QUIET_BUTTON_HEIGHT,
        }) * layout.scale,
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
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        let rect = attack_button_rect(&portrait);
        assert_eq!(
            (rect.x, rect.y, rect.width, rect.height),
            (414.0, 938.0, 170.0, 82.0)
        );
    }
}
