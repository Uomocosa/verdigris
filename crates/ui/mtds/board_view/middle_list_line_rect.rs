use crate::layout;
use crate::{BoardLayout, BoardView};

pub fn middle_list_line_rect(layout: &BoardLayout, index: usize, count: usize) -> layout::Rect {
    let (width_design, centre_x, centre_y) = match layout.orientation {
        layout::Orientation::Landscape => (
            layout::LIST_WIDTH,
            layout::LIST_CENTRE_X,
            layout::LIST_CENTRE_Y,
        ),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_LIST_WIDTH,
            layout::PORTRAIT_DESIGN_WIDTH * 0.5,
            layout::PORTRAIT_DESIGN_HEIGHT * 0.38,
        ),
    };
    let width = match layout.orientation {
        layout::Orientation::Landscape => width_design * layout.scale,
        layout::Orientation::Portrait => (layout.viewport_width - 32.0).max(0.0),
    };
    let line = BoardView::list_line_height(layout);
    let total = line * f32::from(u16::try_from(count).unwrap_or(u16::MAX));
    let centre = layout.point(
        centre_x,
        centre_y,
        layout::HorizontalAnchor::Centre,
        layout::VerticalAnchor::Centre,
    );
    let x = match layout.orientation {
        layout::Orientation::Landscape => width.mul_add(-0.5, centre.x),
        layout::Orientation::Portrait => (layout.viewport_width - width) * 0.5,
    };
    layout::Rect {
        x,
        y: line.mul_add(
            f32::from(u16::try_from(index).unwrap_or(u16::MAX)),
            total.mul_add(-0.5, centre.y),
        ),
        width,
        height: line,
    }
}

// no test_usage necessary
