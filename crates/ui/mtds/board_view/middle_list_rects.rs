use crate::layout;
use crate::{BoardLayout, BoardView};

pub fn middle_list_rects(layout: &BoardLayout, texts: &[String]) -> Vec<layout::Rect> {
    let width = BoardView::needed_list_width(layout, texts);
    let line = BoardView::list_line_height(layout);
    let heights: Vec<f32> = texts
        .iter()
        .map(|text| {
            line * f32::from(
                u16::try_from(BoardView::list_wrapped_lines(layout, text, width))
                    .unwrap_or(u16::MAX),
            )
        })
        .collect();
    let total: f32 = heights.iter().sum();
    let (centre_x, centre_y) = match layout.orientation {
        layout::Orientation::Landscape => (layout::LIST_CENTRE_X, layout::LIST_CENTRE_Y),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_DESIGN_WIDTH * 0.5,
            layout::PORTRAIT_DESIGN_HEIGHT * 0.38,
        ),
    };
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
    let mut y = total.mul_add(-0.5, centre.y);
    heights
        .iter()
        .map(|height| {
            let rect = layout::Rect {
                x,
                y,
                width,
                height: *height,
            };
            y += height;
            rect
        })
        .collect()
}

// no test_usage necessary
