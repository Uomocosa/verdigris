use crate::layout;

pub fn opponent_hand_card_rect(
    layout: &layout::BoardLayout,
    index: usize,
    count: usize,
) -> layout::Rect {
    let count_f = f32::from(u16::try_from(count).unwrap_or(u16::MAX));
    let index_f = f32::from(u16::try_from(index).unwrap_or(u16::MAX));
    let steps_from_middle = (count_f - 1.0).mul_add(-0.5, index_f);
    let span_seven = layout::OPPONENT_HAND_STEP.mul_add(6.0, layout::OPPONENT_HAND_CARD_WIDTH);
    let step = if count <= 7 {
        layout::OPPONENT_HAND_STEP
    } else {
        (span_seven - layout::OPPONENT_HAND_CARD_WIDTH) / (count_f - 1.0).max(1.0)
    };
    let (centre_x, top) = match layout.orientation {
        layout::Orientation::Landscape => {
            (layout::OPPONENT_HAND_CENTRE_X, layout::OPPONENT_HAND_TOP)
        }
        layout::Orientation::Portrait => (
            layout::PORTRAIT_OPPONENT_HAND_CENTRE_X,
            layout::PORTRAIT_OPPONENT_HAND_TOP,
        ),
    };
    let design_x = step.mul_add(
        steps_from_middle,
        centre_x - layout::OPPONENT_HAND_CARD_WIDTH.mul_add(0.5, 0.0),
    );
    let placed_point = layout.point(
        design_x,
        top,
        layout::HorizontalAnchor::Centre,
        layout::VerticalAnchor::Top,
    );
    layout::Rect {
        x: placed_point.x,
        y: placed_point.y,
        width: layout::OPPONENT_HAND_CARD_WIDTH * layout.scale,
        height: layout::OPPONENT_HAND_CARD_HEIGHT * layout.scale,
    }
}

#[cfg(test)]
mod tests {
    use super::opponent_hand_card_rect;
    use crate::layout::BoardLayout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let middle = opponent_hand_card_rect(&layout, 2, 5);
        assert_eq!(
            (middle.x, middle.y, middle.width, middle.height),
            (604.0, -62.0, 62.0, 87.0)
        );
        assert_eq!(middle.width.mul_add(0.5, middle.x), 635.0);
        let first = opponent_hand_card_rect(&layout, 0, 5);
        assert_eq!(first.x, 532.0);
    }

    #[test]
    fn more_than_seven_backs_shrink_the_step_not_the_fan() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let first = opponent_hand_card_rect(&layout, 0, 10);
        let last = opponent_hand_card_rect(&layout, 9, 10);
        assert!(((last.x + last.width - first.x) - 278.0).abs() < 0.01);
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        let middle = opponent_hand_card_rect(&portrait, 2, 5);
        assert_eq!((middle.x, middle.y), (369.0, -64.0));
        assert_eq!(middle.width.mul_add(0.5, middle.x), 400.0);
    }
}
