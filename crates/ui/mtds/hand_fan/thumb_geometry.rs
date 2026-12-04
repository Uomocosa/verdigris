use crate::views;

pub fn thumb_geometry(track_width: f32, offset: usize, total: usize, visible: usize) -> (f32, f32) {
    if total <= visible {
        return (track_width, 0.0);
    }
    let total_scalar = views::HandFan::scalar_count(total);
    let width = track_width * views::HandFan::scalar_count(visible) / total_scalar;
    let travel = track_width - width;
    let last = views::HandFan::scalar_count(total.saturating_sub(visible));
    let start =
        travel * views::HandFan::scalar_count(offset.min(total.saturating_sub(visible))) / last;
    (width, start)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::layout;

    use super::thumb_geometry;

    #[test]
    fn test_usage() {
        let (width, start) = thumb_geometry(400.0, 0, 7, 7);
        assert!((width - 400.0).abs() < 0.001);
        assert!(start.abs() < f32::EPSILON);
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    #[case(10)]
    fn thumb_fills_the_track_without_paging(#[case] total: usize) {
        let visible = total.min(layout::LANDSCAPE_HAND_VISIBLE_MAX);
        let (width, start) = thumb_geometry(400.0, 0, total, visible);
        assert!((width - 400.0).abs() < 0.001);
        assert!(start.abs() < f32::EPSILON);
    }

    #[test]
    fn thumb_shrinks_and_travels_with_more_cards() {
        let (narrow, at_start) = thumb_geometry(400.0, 0, 60, 10);
        assert!((narrow - 400.0 / 6.0).abs() < 0.01);
        assert!(at_start.abs() < 0.01);
        let (same_width, at_end) = thumb_geometry(400.0, 50, 60, 10);
        assert!((same_width - narrow).abs() < 0.001);
        assert!((at_end - (400.0 - narrow)).abs() < 0.01);
    }

    #[test]
    fn thumb_reaches_the_track_end_on_the_last_page() {
        let (width, start) = thumb_geometry(400.0, 1, 11, 10);
        assert!((width - 400.0 * 10.0 / 11.0).abs() < 0.01);
        assert!((start - (400.0 - width)).abs() < 0.01);
    }
}
