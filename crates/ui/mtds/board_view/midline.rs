use gpui::{
    AnyElement, IntoElement, ParentElement, PathBuilder, Styled, canvas, div, point, px, rgb,
};

use crate::BoardView;
use crate::constants::{BRASS, MIDLINE_OPACITY, MIDLINE_THICKNESS};

const DIAMOND_HALF: f32 = 7.0;

pub fn midline(width: f32, height: f32, y: f32) -> AnyElement {
    let scale = BoardView::board_scale(width, height);
    let (left, right) = BoardView::midline_ends(width, height);
    let thickness = MIDLINE_THICKNESS * scale;
    let centre = width * 0.5;
    let half = DIAMOND_HALF * scale;
    let brass = rgb(BRASS);
    let diamond = canvas(
        move |_bounds, _window, _cx| {},
        move |_bounds, (), window, _cx| {
            let mut path = PathBuilder::fill();
            path.move_to(point(px(centre), px(y - half)));
            path.line_to(point(px(centre + half), px(y)));
            path.line_to(point(px(centre), px(y + half)));
            path.line_to(point(px(centre - half), px(y)));
            path.close();
            if let Ok(path) = path.build() {
                window.paint_path(path, brass);
            }
        },
    )
    .absolute()
    .inset_0();
    let line = div()
        .absolute()
        .left(px(left))
        .top(px(thickness.mul_add(-0.5, y)))
        .w(px(right - left))
        .h(px(thickness))
        .bg(rgb(BRASS).opacity(MIDLINE_OPACITY));
    div().absolute().inset_0().child(line).child(diamond).into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::BoardView;

    use super::midline;

    #[test]
    fn test_usage() {
        let width = 1280.0_f32;
        let height = 800.0_f32;
        midline(width, height, height * 0.5);
        let (portrait_left, portrait_right) = BoardView::midline_ends(800.0, 1280.0);
        assert!(width > height);
        assert!((portrait_left - 80.0).abs() < 0.001);
        assert!((portrait_right - 720.0).abs() < 0.001);
    }
}
