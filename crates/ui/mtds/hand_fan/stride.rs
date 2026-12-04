use crate::views;

pub fn stride(visible: usize, width: f32) -> f32 {
    if visible <= 1 {
        return 0.0;
    }
    let gaps = views::HandFan::scalar_count(visible.saturating_sub(1));
    let card_width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT;
    let natural = (width - card_width) / gaps;
    natural.min(card_width)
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
        assert!((stride(7, layout::HAND_FAN_WIDTH) - card_width).abs() < 0.001);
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
    fn stride_keeps_full_card_width_below_the_limit(#[case] visible: usize) {
        let card_width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT;
        assert!((stride(visible, layout::HAND_FAN_WIDTH) - card_width).abs() < 0.001);
    }

    #[test]
    fn stride_overlaps_cards_to_fit_the_fan_width() {
        let card_width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT;
        let step = stride(10, layout::HAND_FAN_WIDTH);
        assert!(step > 0.0 && step < card_width);
        let shown = step.mul_add(views::HandFan::scalar_count(9), card_width);
        assert!((shown - layout::HAND_FAN_WIDTH).abs() < 0.01);
    }

    #[test]
    fn stride_keeps_full_card_width_in_a_narrow_portrait_fan() {
        let card_width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT;
        let portrait_width = layout::BoardLayout::from_viewport(800.0, 1280.0).fan_width;
        assert!((stride(6, portrait_width) - card_width).abs() < 0.001);
    }
}
