use crate::layout;
use crate::{BoardLayout, BoardView};

pub fn card_menu_rects(
    layout: &BoardLayout,
    card_rect: layout::Rect,
    texts: &[String],
) -> Vec<layout::Rect> {
    let width =
        BoardView::needed_list_width(layout, texts).max(layout::CARD_MENU_WIDTH * layout.scale);
    let mut x = layout::CARD_MENU_GAP.mul_add(layout.scale, card_rect.x + card_rect.width);
    if x + width > layout.viewport_width - 8.0 {
        x = (layout::CARD_MENU_GAP.mul_add(-layout.scale, card_rect.x) - width).max(8.0);
    }
    let line = BoardView::list_line_height(layout);
    let mut y = card_rect.y;
    texts
        .iter()
        .map(|text| {
            let height = line
                * f32::from(
                    u16::try_from(BoardView::list_wrapped_lines(layout, text, width))
                        .unwrap_or(u16::MAX),
                );
            let rect = layout::Rect {
                x,
                y,
                width,
                height,
            };
            y += height;
            rect
        })
        .collect()
}

// no test_usage necessary
