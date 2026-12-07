use crate::views;

pub fn stride(visible: usize, width: f32) -> f32 {
    if visible <= 1 {
        return 0.0;
    }
    let gaps = views::HandFan::scalar_count(visible.saturating_sub(1));
    let card_width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT;
    let natural = ((width - card_width) / gaps).max(0.0);
    (card_width * views::HAND_FAN_STRIDE_RATIO).min(natural)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::layout;
    use crate::views;

    use super::stride;

    #[test]
    fn test_usage() {
        let card_width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT;
        let expected = card_width * views::HAND_FAN_STRIDE_RATIO;
        assert!((stride(7, layout::HAND_FAN_WIDTH) - expected).abs() < 0.001);
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    fn stride_collapses_for_zero_or_one_card(#[case] visible: usize) {
        assert!(stride(visible, layout::HAND_FAN_WIDTH).abs() < f32::EPSILON);
    }

    #[rstest]
    #[case(2)]
    #[case(5)]
    #[case(7)]
    #[case(10)]
    fn stride_overlaps_every_neighbour(#[case] visible: usize) {
        let card_width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT;
        let expected = card_width * views::HAND_FAN_STRIDE_RATIO;
        assert!((stride(visible, layout::HAND_FAN_WIDTH) - expected).abs() < 0.001);
        assert!(expected < card_width);
    }

    #[test]
    fn stride_keeps_the_overlapped_fan_inside_the_fan_width() {
        let card_width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT;
        let step = stride(10, layout::HAND_FAN_WIDTH);
        let shown = step.mul_add(views::HandFan::scalar_count(9), card_width);
        assert!(step > 0.0 && shown <= layout::HAND_FAN_WIDTH);
    }

    #[test]
    fn stride_overlaps_in_a_narrow_portrait_fan_too() {
        let card_width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT;
        let expected = card_width * views::HAND_FAN_STRIDE_RATIO;
        let portrait_width = layout::BoardLayout::from_viewport(800.0, 1280.0).fan_width;
        assert!((stride(6, portrait_width) - expected).abs() < 0.001);
    }
}
