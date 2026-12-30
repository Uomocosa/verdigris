use crate::layout;

#[must_use]
pub fn lerp_rect(from: layout::Rect, to: layout::Rect, t: f32) -> layout::Rect {
    layout::Rect {
        x: from.x.mul_add(1.0 - t, to.x * t),
        y: from.y.mul_add(1.0 - t, to.y * t),
        width: from.width.mul_add(1.0 - t, to.width * t),
        height: from.height.mul_add(1.0 - t, to.height * t),
    }
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;
    use crate::layout;

    #[test]
    fn test_usage() {
        let from = layout::Rect {
            x: 0.0,
            y: 10.0,
            width: 100.0,
            height: 50.0,
        };
        let to = layout::Rect {
            x: 200.0,
            y: 110.0,
            width: 300.0,
            height: 150.0,
        };
        assert_eq!(BoardMotion::lerp_rect(from, to, 0.0), from);
        assert_eq!(BoardMotion::lerp_rect(from, to, 1.0), to);
        let mid = BoardMotion::lerp_rect(from, to, 0.5);
        assert_eq!(
            (mid.x, mid.y, mid.width, mid.height),
            (100.0, 60.0, 200.0, 100.0)
        );
    }
}
