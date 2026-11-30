use core::cmp::Ordering;

use gpui::ScrollDelta;

pub fn scroll_step(delta: &ScrollDelta) -> isize {
    let vertical = match delta {
        ScrollDelta::Pixels(position) => f32::from(position.y),
        ScrollDelta::Lines(position) => position.y,
    };
    match vertical.total_cmp(&0.0) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

#[cfg(test)]
mod tests {
    use gpui::{ScrollDelta, point, px};
    use rstest::rstest;

    use super::scroll_step;

    #[test]
    fn test_usage() {
        assert_eq!(scroll_step(&ScrollDelta::Lines(point(0.0, 3.0))), 1);
    }

    #[rstest]
    #[case(5.0, 1)]
    #[case(-5.0, -1)]
    #[case(0.0, 0)]
    fn scroll_step_follows_pixel_wheel_notches(#[case] vertical: f32, #[case] expected: isize) {
        let delta = ScrollDelta::Pixels(point(px(0.0), px(vertical)));
        assert_eq!(scroll_step(&delta), expected);
    }

    #[rstest]
    #[case(2.0, 1)]
    #[case(-1.0, -1)]
    #[case(0.0, 0)]
    fn scroll_step_follows_line_deltas(#[case] vertical: f32, #[case] expected: isize) {
        let delta = ScrollDelta::Lines(point(0.0, vertical));
        assert_eq!(scroll_step(&delta), expected);
    }
}
