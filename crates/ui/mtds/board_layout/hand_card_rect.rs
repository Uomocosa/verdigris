use crate::layout;

pub fn hand_card_rect(layout: &layout::BoardLayout, index: usize, count: usize) -> layout::Rect {
    let count_f = f32::from(u16::try_from(count).unwrap_or(u16::MAX));
    let index_f = f32::from(u16::try_from(index).unwrap_or(u16::MAX));
    let steps_from_middle = (count_f - 1.0).mul_add(-0.5, index_f);
    let fan_width = match layout.orientation {
        layout::Orientation::Landscape => layout::HAND_FAN_WIDTH_DESIGN,
        layout::Orientation::Portrait => layout::PORTRAIT_HAND_FAN_WIDTH_DESIGN,
    };
    let step = if count <= 7 {
        layout::HAND_STEP_DESIGN
    } else {
        (fan_width - layout.hand_card_width_design) / (count_f - 1.0).max(1.0)
    };
    let centre_x = match layout.orientation {
        layout::Orientation::Landscape => layout::BOARD_CENTRE_X,
        layout::Orientation::Portrait => layout::PORTRAIT_BOARD_CENTRE_X,
    };
    let design_x = step.mul_add(
        steps_from_middle,
        centre_x - layout.hand_card_width_design.mul_add(0.5, 0.0),
    );
    let design_y = layout::HAND_DROP_PER_STEP_SQUARED
        .mul_add(steps_from_middle.powi(2), layout.hand_top_design);
    let placed_point = layout.point(
        design_x,
        design_y,
        layout::HorizontalAnchor::Centre,
        layout::VerticalAnchor::Bottom,
    );
    layout::Rect {
        x: placed_point.x,
        y: placed_point.y,
        width: layout.hand_card_width_design * layout.scale,
        height: layout.hand_card_height_design * layout.scale,
    }
}

#[cfg(test)]
mod tests {
    use super::hand_card_rect;
    use crate::layout::BoardLayout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let centre = hand_card_rect(&layout, 3, 7);
        assert_eq!(
            (centre.x, centre.y, centre.width, centre.height),
            (565.0, 682.0, 150.0, 209.0)
        );
        let first = hand_card_rect(&layout, 0, 7);
        assert_eq!(first.x, 289.0);
        assert_eq!(first.y, 3.5_f32.mul_add(9.0, 682.0));
        let last = hand_card_rect(&layout, 6, 7);
        assert_eq!(last.x + last.width, 991.0);
    }

    #[test]
    fn more_than_seven_cards_shrink_the_step_not_the_fan() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let first = hand_card_rect(&layout, 0, 10);
        let last = hand_card_rect(&layout, 9, 10);
        let span = last.x + last.width - first.x;
        assert!((span - 702.0).abs() < 0.01, "span {span}");
        assert!(((first.x + last.x + last.width).mul_add(0.5, -640.0)).abs() < 0.01);
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        let centre = hand_card_rect(&portrait, 3, 7);
        assert_eq!(
            (centre.x, centre.y, centre.width, centre.height),
            (308.0, 1022.0, 184.0, 257.0)
        );
        let first10 = hand_card_rect(&portrait, 0, 10);
        let last10 = hand_card_rect(&portrait, 9, 10);
        assert!(((last10.x + last10.width - first10.x) - 736.0).abs() < 0.01);
    }
}
