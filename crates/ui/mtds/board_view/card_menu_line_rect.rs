use crate::layout;
use crate::{BoardLayout, BoardView};

pub fn card_menu_line_rect(
    layout: &BoardLayout,
    card_rect: layout::Rect,
    index: usize,
) -> layout::Rect {
    let width = layout::CARD_MENU_WIDTH * layout.scale;
    let mut x = layout::CARD_MENU_GAP.mul_add(layout.scale, card_rect.x + card_rect.width);
    if x + width > layout.viewport_width - 8.0 {
        x = (layout::CARD_MENU_GAP.mul_add(-layout.scale, card_rect.x) - width).max(8.0);
    }
    layout::Rect {
        x,
        y: BoardView::list_line_height(layout).mul_add(
            f32::from(u16::try_from(index).unwrap_or(u16::MAX)),
            card_rect.y,
        ),
        width,
        height: BoardView::list_line_height(layout),
    }
}

// no test_usage necessary
