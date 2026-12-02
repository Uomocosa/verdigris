use crate::views;

pub fn rise_at(slot: f32, visible: usize) -> f32 {
    if visible <= 1 {
        return 0.0;
    }
    let span = views::HandFan::scalar_count(visible.saturating_sub(1));
    let centered = (slot / span).mul_add(2.0, -1.0);
    views::HAND_FAN_EDGE_DROP * centered.powi(2)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::rise_at;
    use crate::views;

    #[test]
    fn test_usage() {
        assert!((rise_at(0.0, 3) - views::HAND_FAN_EDGE_DROP).abs() < 0.001);
        assert!(rise_at(1.0, 3).abs() < 0.001);
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    fn rise_at_is_flat_for_zero_or_one_card(#[case] visible: usize) {
        assert!(rise_at(0.0, visible).abs() < f32::EPSILON);
        assert!(rise_at(views::HandFan::scalar_count(visible), visible).abs() < f32::EPSILON);
    }

    #[rstest]
    #[case(0.0, 7)]
    #[case(6.0, 7)]
    #[case(0.0, 10)]
    #[case(9.0, 10)]
    fn rise_at_drops_edge_cards(#[case] slot: f32, #[case] visible: usize) {
        assert!((rise_at(slot, visible) - views::HAND_FAN_EDGE_DROP).abs() < 0.01);
    }

    #[rstest]
    #[case(3.0, 7)]
    #[case(1.0, 3)]
    #[case(4.0, 9)]
    fn rise_at_peaks_at_the_centre(#[case] slot: f32, #[case] visible: usize) {
        assert!(rise_at(slot, visible).abs() < 0.01);
    }

    #[test]
    fn rise_at_interpolates_between_whole_slots() {
        let expected = views::HAND_FAN_EDGE_DROP * 0.25;
        assert!((rise_at(0.5, 3) - expected).abs() < 0.01);
    }
}
