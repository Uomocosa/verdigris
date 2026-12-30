use crate::layout;

pub fn info_button_rect(layout: &layout::BoardLayout) -> layout::Rect {
    let side = layout::MIDLINE_BUTTON_HEIGHT * layout.scale;
    let placed_point = layout.point(
        layout::INFO_BUTTON_X,
        layout::MIDLINE_Y,
        layout::HorizontalAnchor::Left,
        layout::VerticalAnchor::Centre,
    );
    layout::Rect {
        x: placed_point.x,
        y: side.mul_add(-0.5, placed_point.y),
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
    }
}
