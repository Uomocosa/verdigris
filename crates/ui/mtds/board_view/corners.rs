use gpui::{AnyElement, IntoElement, PathBuilder, Styled, canvas, point, px, rgb};

use crate::constants;
use crate::layout;

const CORNER_INSET: f32 = 12.0;
const CORNER_REACH: f32 = 74.0;
const CORNER_TURN: f32 = 24.0;

pub fn corners(layout: &layout::BoardLayout) -> AnyElement {
    let width = layout.viewport_width;
    let height = layout.viewport_height;
    let scale = layout.table_scale;
    let corner_inset = CORNER_INSET * scale;
    let brass = rgb(constants::BRASS);
    canvas(
        move |_bounds, _window, _cx| {},
        move |_bounds, (), window, _cx| {
            let anchors = [
                (corner_inset, corner_inset, 1.0_f32, 1.0_f32),
                (width - corner_inset, corner_inset, -1.0, 1.0),
                (corner_inset, height - corner_inset, 1.0, -1.0),
                (width - corner_inset, height - corner_inset, -1.0, -1.0),
            ];
            for (anchor_x, anchor_y, sign_x, sign_y) in anchors {
                let at = |x: f32, y: f32| {
                    point(
                        px((sign_x * x).mul_add(scale, anchor_x)),
                        px((sign_y * y).mul_add(scale, anchor_y)),
                    )
                };
                let mut outer = PathBuilder::stroke(px(2.0 * scale));
                outer.move_to(at(0.0, CORNER_REACH));
                outer.line_to(at(0.0, CORNER_TURN));
                outer.line_to(at(CORNER_TURN, 0.0));
                outer.line_to(at(CORNER_REACH, 0.0));
                if let Ok(path) = outer.build() {
                    window.paint_path(path, brass);
                }
                let mut inner = PathBuilder::stroke(px(scale));
                inner.move_to(at(7.0, 60.0));
                inner.line_to(at(7.0, 28.0));
                inner.line_to(at(28.0, 7.0));
                inner.line_to(at(60.0, 7.0));
                if let Ok(path) = inner.build() {
                    window.paint_path(path, brass);
                }
                let mut diamond = PathBuilder::fill();
                diamond.move_to(at(14.0, 6.0));
                diamond.line_to(at(22.0, 14.0));
                diamond.line_to(at(14.0, 22.0));
                diamond.line_to(at(6.0, 14.0));
                diamond.close();
                if let Ok(path) = diamond.build() {
                    window.paint_path(path, brass);
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::layout;

    use super::corners;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        corners(&layout);
        assert!(layout.viewport_width > layout.viewport_height);
    }
}
