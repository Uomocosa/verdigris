use crate::views;

pub fn tilt_at(slot: f32, visible: usize) -> f32 {
    if visible < 2 {
        return 0.0;
    }
    let centre = views::HandFan::scalar_count(visible.saturating_sub(1)) * 0.5;
    (slot - centre) / centre * views::HAND_FAN_MAX_TILT_DEG
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::tilt_at;
    use crate::views;

    #[test]
    fn test_usage() {
        assert!((tilt_at(0.0, 7) + views::HAND_FAN_MAX_TILT_DEG).abs() < 0.001);
        assert!(tilt_at(3.0, 7).abs() < f32::EPSILON);
        assert!((tilt_at(6.0, 7) - views::HAND_FAN_MAX_TILT_DEG).abs() < 0.001);
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    fn tilt_at_is_flat_for_zero_or_one_card(#[case] visible: usize) {
        assert!(tilt_at(0.0, visible).abs() < f32::EPSILON);
        assert!(tilt_at(views::HandFan::scalar_count(visible), visible).abs() < f32::EPSILON);
    }

    #[rstest]
    #[case(0.0, 7)]
    #[case(6.0, 7)]
    #[case(0.0, 10)]
    #[case(9.0, 10)]
    fn tilt_at_reaches_the_max_at_the_edges(#[case] slot: f32, #[case] visible: usize) {
        assert!((tilt_at(slot, visible).abs() - views::HAND_FAN_MAX_TILT_DEG).abs() < 0.01);
    }

    #[rstest]
    #[case(3.0, 7)]
    #[case(1.0, 3)]
    #[case(4.0, 9)]
    fn tilt_at_is_zero_at_the_centre(#[case] slot: f32, #[case] visible: usize) {
        assert!(tilt_at(slot, visible).abs() < 0.01);
    }

    #[test]
    fn tilt_at_leans_left_on_the_left_and_right_on_the_right() {
        assert!(tilt_at(0.0, 7) < 0.0);
        assert!(tilt_at(6.0, 7) > 0.0);
    }
}
