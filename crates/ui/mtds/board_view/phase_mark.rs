use gpui::{AnyElement, IntoElement, PathBuilder, Styled, canvas, point, px, rgb, rgba};

use crate::BoardView;
use crate::constants;
use crate::views::{MarkShape, PHASE_DARK, PHASE_LIT, PHASE_LIT_EDGE};

const MARK_SIZE: f32 = 18.0;
const MARK_LIT_SIZE: f32 = 24.0;

pub fn phase_mark(index: usize, lit: bool, scale: f32) -> AnyElement {
    let shape = BoardView::mark_shape(index);
    let size = (if lit { MARK_LIT_SIZE } else { MARK_SIZE }) * scale;
    let unit = size / 24.0;
    let fill = if lit {
        rgb(PHASE_LIT)
    } else {
        rgba(PHASE_DARK)
    };
    let edge = if lit {
        rgb(PHASE_LIT_EDGE)
    } else {
        rgb(constants::BRASS)
    };
    let stroke_width = px(if shape == MarkShape::Cross { 4.0 } else { 2.0 } * unit);
    canvas(
        move |_bounds, _window, _cx| {},
        move |bounds, (), window, _cx| {
            let at = |x: f32, y: f32| {
                point(
                    px(x.mul_add(unit, f32::from(bounds.origin.x))),
                    px(y.mul_add(unit, f32::from(bounds.origin.y))),
                )
            };
            let outline = |path: &mut PathBuilder| match shape {
                MarkShape::Diamond => {
                    path.move_to(at(12.0, 3.0));
                    path.line_to(at(21.0, 12.0));
                    path.line_to(at(12.0, 21.0));
                    path.line_to(at(3.0, 12.0));
                    path.close();
                }
                MarkShape::Square => {
                    path.move_to(at(5.0, 3.0));
                    path.line_to(at(19.0, 3.0));
                    path.line_to(at(19.0, 21.0));
                    path.line_to(at(5.0, 21.0));
                    path.close();
                }
                MarkShape::Cross => {
                    path.move_to(at(4.0, 4.0));
                    path.line_to(at(20.0, 20.0));
                    path.move_to(at(20.0, 4.0));
                    path.line_to(at(4.0, 20.0));
                }
            };
            if shape != MarkShape::Cross {
                let mut filled = PathBuilder::fill();
                outline(&mut filled);
                if let Ok(path) = filled.build() {
                    window.paint_path(path, fill);
                }
            }
            let mut stroked = PathBuilder::stroke(stroke_width);
            outline(&mut stroked);
            if let Ok(path) = stroked.build() {
                window.paint_path(path, edge);
            }
        },
    )
    .w(px(size))
    .h(px(size))
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::phase_mark;

    #[test]
    fn test_usage() {
        let _lit = phase_mark(1, true, 1.0);
        let _dark = phase_mark(2, false, 1.0);
        let scale = 2.0;
        let _big = phase_mark(0, false, scale);
        assert_eq!(scale, 2.0);
    }
}
