use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::BoardView;
use crate::layout;
use crate::views;

pub fn online_new_game_panel(
    snapshot: &views::OnlineSnapshot,
    layout: &views::OnlineStartLayout,
) -> AnyElement {
    let mut panel = BoardView::online_panel(layout::Rect {
        x: layout.new_x,
        y: layout.new_y,
        width: layout.new_w,
        height: layout.new_h,
    })
    .flex()
    .flex_col()
    .px(px(layout.pad_x))
    .py(px(layout.pad_y))
    .child(BoardView::online_heading("New game"))
    .child(BoardView::online_spacer(16.0))
    .child(BoardView::online_label("Format"));
    let mut format_row = div().flex().flex_row().gap(px(10.0)).h(px(layout.tile_h));
    for format in &snapshot.formats {
        format_row = format_row.child(BoardView::online_tile(
            &format.label,
            &format.sub,
            format.selected,
            &[],
            layout.tile_w,
            layout.tile_h,
        ));
    }
    panel = panel
        .child(BoardView::online_spacer(8.0))
        .child(format_row)
        .child(BoardView::online_spacer(18.0))
        .child(BoardView::online_label("Your deck"));
    let mut deck_row = div().flex().flex_row().gap(px(10.0)).h(px(layout.tile_h));
    for deck in &snapshot.decks {
        deck_row = deck_row.child(BoardView::online_tile(
            &deck.name,
            "",
            deck.selected,
            &deck.symbols,
            layout.tile_w,
            layout.tile_h,
        ));
    }
    panel
        .child(BoardView::online_spacer(8.0))
        .child(deck_row)
        .child(BoardView::online_spacer(22.0))
        .child(BoardView::online_primary_button("Create game"))
        .into_any_element()
}

// no test_usage necessary
