use crate::views;

pub fn rise(index: usize, visible: usize) -> f32 {
    if visible <= 1 {
        return 0.0;
    }
    let span = views::HandFan::scalar_count(visible.saturating_sub(1));
    let position = views::HandFan::scalar_count(index) / span;
    let centered = position.mul_add(2.0, -1.0);
    views::HAND_FAN_EDGE_DROP * centered.powi(2)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::views;

    use super::rise;

    #[test]
    fn test_usage() {
        assert!((rise(0, 3) - views::HAND_FAN_EDGE_DROP).abs() < 0.001);
        assert!(rise(1, 3).abs() < 0.001);
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    fn rise_is_flat_for_zero_or_one_card(#[case] visible: usize) {
        assert!(rise(0, visible).abs() < f32::EPSILON);
    }

    #[rstest]
    #[case(0, 7)]
    #[case(6, 7)]
    #[case(0, 10)]
    #[case(9, 10)]
    fn rise_drops_edge_cards(#[case] index: usize, #[case] visible: usize) {
        assert!((rise(index, visible) - views::HAND_FAN_EDGE_DROP).abs() < 0.01);
    }

    #[rstest]
    #[case(3, 7)]
    #[case(1, 3)]
    #[case(4, 9)]
    fn rise_peaks_at_the_centre(#[case] index: usize, #[case] visible: usize) {
        assert!(rise(index, visible).abs() < 0.01);
    }
}
