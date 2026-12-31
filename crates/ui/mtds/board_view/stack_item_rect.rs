use crate::layout;
use crate::{BoardLayout, BoardView};

#[must_use]
pub fn stack_item_rect(layout: &BoardLayout, index: usize) -> layout::Rect {
    let (design_x, design_y, width_design) = match layout.orientation {
        layout::Orientation::Landscape => (
            layout::DESIGN_WIDTH - 22.0 - layout::STACK_WIDTH,
            layout::STACK_TOP,
            layout::STACK_WIDTH,
        ),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_STACK_X,
            layout::PORTRAIT_STACK_TOP,
            layout::STACK_WIDTH,
        ),
    };
    let horizontal = match layout.orientation {
        layout::Orientation::Landscape => layout::HorizontalAnchor::Right,
        layout::Orientation::Portrait => layout::HorizontalAnchor::Left,
    };
    let point = layout.point(design_x, design_y, horizontal, layout::VerticalAnchor::Top);
    let top = match layout.orientation {
        layout::Orientation::Landscape => point.y,
        layout::Orientation::Portrait => {
            let concede = BoardView::concede_rect(layout);
            12.0_f32.mul_add(layout.scale, concede.y + concede.height)
        }
    };
    let step = (layout::STACK_ITEM_HEIGHT + layout::STACK_ITEM_GAP) * layout.scale;
    layout::Rect {
        x: point.x,
        y: step.mul_add(f32::from(u16::try_from(index).unwrap_or(u16::MAX)), top),
        width: width_design * layout.scale,
        height: layout::STACK_ITEM_HEIGHT * layout.scale,
    }
}

// no test_usage necessary
