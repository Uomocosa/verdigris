use crate::layout;
use crate::views;

pub fn stride(visible: usize, scale: f32) -> f32 {
    if visible <= 1 {
        return 0.0;
    }
    let gaps = views::HandFan::scalar_count(visible.saturating_sub(1));
    let natural = (layout::HAND_FAN_WIDTH_DESIGN - layout::HAND_CARD_WIDTH_DESIGN) / gaps;
    layout::HAND_STEP_DESIGN.min(natural) * scale
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::stride;
    use crate::layout;

    #[test]
    fn test_usage() {
        assert!((stride(7, 1.0) - layout::HAND_STEP_DESIGN).abs() < 0.001);
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    fn stride_collapses_for_zero_or_one_card(#[case] visible: usize) {
        assert!(stride(visible, 1.0).abs() < f32::EPSILON);
    }

    #[rstest]
    #[case(2)]
    #[case(5)]
    #[case(7)]
    fn stride_is_the_design_step_up_to_seven_cards(#[case] visible: usize) {
        assert!((stride(visible, 1.0) - 92.0).abs() < 0.001);
    }

    #[test]
    fn stride_shrinks_so_the_fan_is_no_wider_than_with_seven() {
        let card_width = layout::HAND_CARD_WIDTH_DESIGN;
        for visible in [8, 10, 15, 30] {
            let step = stride(visible, 1.0);
            let shown = step.mul_add(
                f32::from(u16::try_from(visible - 1).unwrap_or(u16::MAX)),
                card_width,
            );
            assert!(
                shown <= layout::HAND_FAN_WIDTH_DESIGN + 0.001,
                "{visible} cards span {shown}"
            );
        }
        assert!((stride(10, 1.0) - (702.0 - 150.0) / 9.0).abs() < 0.001);
    }

    #[test]
    fn stride_scales_with_the_window() {
        assert!((stride(7, 2.0) - 184.0).abs() < 0.001);
        assert!((stride(7, 0.5) - 46.0).abs() < 0.001);
    }
}
