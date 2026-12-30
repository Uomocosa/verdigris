use crate::layout;

pub fn rects_moved(a: layout::Rect, b: layout::Rect) -> bool {
    (a.x - b.x).abs() > 0.5
        || (a.y - b.y).abs() > 0.5
        || (a.width - b.width).abs() > 0.5
        || (a.height - b.height).abs() > 0.5
}

// no test_usage necessary
