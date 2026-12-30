use gpui::{
    AnyElement, IntoElement, ParentElement, PathBuilder, Styled, canvas, div, point, px, rgb,
};

use crate::constants::{BRASS, MIDLINE_OPACITY, MIDLINE_THICKNESS};
use crate::layout;

const DIAMOND_HALF: f32 = 7.0;

pub fn midline(layout: &layout::BoardLayout) -> AnyElement {
    let scale = layout.scale;
    let (left, right) = layout.midline_range();
    let (centre_design_x, centre_design_y) = match layout.orientation {
        layout::Orientation::Landscape => (layout::BOARD_CENTRE_X, layout::MIDLINE_Y),
        layout::Orientation::Portrait => (310.0, layout::PORTRAIT_MIDLINE_Y),
    };
    let centre = layout.point(
        centre_design_x,
        centre_design_y,
        layout::HorizontalAnchor::Centre,
        layout::VerticalAnchor::Centre,
    );
    let y = layout.midline_y();
    let thickness = MIDLINE_THICKNESS * scale;
    let half = DIAMOND_HALF * scale;
    let centre_x = centre.x;
    let brass = rgb(BRASS);
    let diamond = canvas(
        move |_bounds, _window, _cx| {},
        move |_bounds, (), window, _cx| {
            let mut path = PathBuilder::fill();
            path.move_to(point(px(centre_x), px(y - half)));
            path.line_to(point(px(centre_x + half), px(y)));
            path.line_to(point(px(centre_x), px(y + half)));
            path.line_to(point(px(centre_x - half), px(y)));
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
    use crate::layout;

    use super::midline;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        midline(&layout);
        let (portrait_left, portrait_right) =
            layout::BoardLayout::from_viewport(800.0, 1280.0).midline_range();
        assert!(layout.viewport_width > layout.viewport_height);
        assert!((portrait_left - 60.0).abs() < 0.001);
        assert!((portrait_right - 560.0).abs() < 0.001);
        assert!((layout.midline_y() - 301.0).abs() < 0.001);
        let portrait = layout::BoardLayout::from_viewport(800.0, 1280.0);
        assert!((portrait.midline_y() - 444.0).abs() < 0.001);
    }
}
