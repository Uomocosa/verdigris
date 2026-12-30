use crate::BoardView;

const LANDSCAPE_LEFT: f32 = 390.0;
const LANDSCAPE_RIGHT: f32 = 370.0;
const PORTRAIT_HALF: f32 = 320.0;

pub fn midline_ends(width: f32, height: f32) -> (f32, f32) {
    let scale = BoardView::board_scale(width, height);
    let centre = width * 0.5;
    if width >= height {
        (
            LANDSCAPE_LEFT.mul_add(-scale, centre),
            LANDSCAPE_RIGHT.mul_add(scale, centre),
        )
    } else {
        (
            PORTRAIT_HALF.mul_add(-scale, centre),
            PORTRAIT_HALF.mul_add(scale, centre),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::midline_ends;

    #[test]
    fn test_usage() {
        let (landscape_left, landscape_right) = midline_ends(1280.0, 800.0);
        let (portrait_left, portrait_right) = midline_ends(800.0, 1280.0);
        assert!((landscape_left - 250.0).abs() < 0.001);
        assert!((landscape_right - 1010.0).abs() < 0.001);
        assert!((portrait_left - 80.0).abs() < 0.001);
        assert!((portrait_right - 720.0).abs() < 0.001);
    }
}
