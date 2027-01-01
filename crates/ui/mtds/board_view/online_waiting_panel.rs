use gpui::{AnyElement, IntoElement, ParentElement, Styled, div};

use crate::BoardView;
use crate::layout;
use crate::online;
use crate::views;

pub fn online_waiting_panel(
    snapshot: &views::OnlineSnapshot,
    width: f32,
    height: f32,
) -> (AnyElement, Vec<online::PageElement>) {
    let layout = BoardView::online_waiting_layout(width, height);
    let dots_y = layout.panel_y + layout.pad_y;
    let link_y = dots_y + 16.0 + 16.0 + layout.heading_h + 8.0 + layout.note_h + 16.0;
    let copy_y = link_y + 40.0 + 16.0;
    let back_y = copy_y + 50.0 + 16.0 + 18.0 + 16.0;
    let elements = vec![
        BoardView::online_element(
            "Copy link",
            "copy",
            layout::Rect {
                x: layout.panel_x + layout.pad_x,
                y: copy_y,
                width: layout.inner_w,
                height: 50.0,
            },
            None,
            None,
            None,
        ),
        BoardView::online_element(
            "Back",
            "back",
            layout::Rect {
                x: layout.panel_x + layout.pad_x + (layout.inner_w - layout.back_w) / 2.0,
                y: back_y,
                width: layout.back_w,
                height: layout.back_h,
            },
            None,
            None,
            None,
        ),
    ];
    let root = div()
        .absolute()
        .inset_0()
        .child(BoardView::online_waiting_div(snapshot, &layout))
        .into_any_element();
    (root, elements)
}

// no test_usage necessary
