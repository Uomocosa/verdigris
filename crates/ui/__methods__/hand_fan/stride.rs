use crate::views;

pub fn stride(visible: usize) -> f32 {
    if visible <= 1 {
        return 0.0;
    }
    let gaps = views::HandFan::scalar_count(visible.saturating_sub(1));
    let card_width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT;
    let natural = (views::HAND_FAN_WIDTH - card_width) / gaps;
    natural.min(card_width)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::views;

    use super::stride;

    #[test]
    fn test_usage() {
        let card_width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT;
        assert!((stride(views::HandFan::visible_count(7)) - card_width).abs() < 0.001);
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    fn stride_collapses_for_zero_or_one_card(#[case] visible: usize) {
        assert!(stride(visible).abs() < f32::EPSILON);
    }

    #[rstest]
    #[case(2)]
    #[case(5)]
    #[case(7)]
    fn stride_keeps_full_card_width_below_the_limit(#[case] visible: usize) {
        let card_width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT;
        assert!((stride(visible) - card_width).abs() < 0.001);
    }

    #[test]
    fn stride_overlaps_cards_to_fit_the_fan_width() {
        let card_width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT;
        let step = stride(views::HAND_FAN_VISIBLE_MAX);
        assert!(step > 0.0 && step < card_width);
        let shown = step.mul_add(
            views::HandFan::scalar_count(views::HAND_FAN_VISIBLE_MAX.saturating_sub(1)),
            card_width,
        );
        assert!((shown - views::HAND_FAN_WIDTH).abs() < 0.01);
    }
}
