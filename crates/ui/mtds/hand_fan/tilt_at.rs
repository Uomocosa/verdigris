use crate::layout;
use crate::views;

pub fn tilt_at(slot: f32, visible: usize) -> f32 {
    if visible < 2 {
        return 0.0;
    }
    let centre = views::HandFan::scalar_count(visible.saturating_sub(1)) * 0.5;
    (slot - centre) * layout::HAND_TILT_PER_STEP_DEG
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::tilt_at;

    #[test]
    fn test_usage() {
        assert!((tilt_at(0.0, 7) + 7.5).abs() < 0.001);
        assert!(tilt_at(3.0, 7).abs() < f32::EPSILON);
        assert!((tilt_at(6.0, 7) - 7.5).abs() < 0.001);
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    fn tilt_at_is_flat_for_zero_or_one_card(#[case] visible: usize) {
        assert!(tilt_at(0.0, visible).abs() < f32::EPSILON);
    }

    #[test]
    fn tilt_at_turns_two_and_a_half_degrees_per_step() {
        assert!((tilt_at(2.0, 7) + 2.5).abs() < 0.001);
        assert!((tilt_at(4.0, 7) - 2.5).abs() < 0.001);
        assert!(tilt_at(0.0, 7) < 0.0);
        assert!(tilt_at(6.0, 7) > 0.0);
    }
}
