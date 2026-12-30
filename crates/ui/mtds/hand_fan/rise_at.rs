use crate::layout;
use crate::views;

pub fn rise_at(slot: f32, visible: usize, scale: f32) -> f32 {
    if visible <= 1 {
        return 0.0;
    }
    let centre = views::HandFan::scalar_count(visible.saturating_sub(1)) * 0.5;
    let steps = slot - centre;
    layout::HAND_DROP_PER_STEP_SQUARED * steps.powi(2) * scale
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::rise_at;

    #[test]
    fn test_usage() {
        assert!((rise_at(0.0, 3, 1.0) - 3.5).abs() < 0.001);
        assert!(rise_at(1.0, 3, 1.0).abs() < 0.001);
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    fn rise_at_is_flat_for_zero_or_one_card(#[case] visible: usize) {
        assert!(rise_at(0.0, visible, 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn rise_at_drops_by_three_and_a_half_per_squared_step() {
        assert!((rise_at(0.0, 7, 1.0) - 31.5).abs() < 0.001);
        assert!((rise_at(1.0, 7, 1.0) - 14.0).abs() < 0.001);
        assert!((rise_at(3.0, 7, 1.0)).abs() < 0.001);
        assert!((rise_at(0.0, 7, 2.0) - 63.0).abs() < 0.001);
    }
}
