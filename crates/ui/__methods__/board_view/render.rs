use gpui::{Context, IntoElement, ParentElement, Styled, Window, div, px, rgb};

use crate::BoardView;
use crate::constants::{BACKGROUND, HEADER_BACKGROUND, TEXT};
use crate::views;

pub fn render(
    view: &BoardView,
    _window: &mut Window,
    _cx: &mut Context<BoardView>,
) -> impl IntoElement {
    let board = &view.snapshot;
    let opponent = board.players.last().map_or_else(views::PlayerArea::default, |player| {
        BoardView::player_area(board, player)
    });
    let active = board.players.first().map_or_else(views::PlayerArea::default, |player| {
        BoardView::player_area(board, player)
    });
    div()
        .flex()
        .flex_col()
        .size_full()
        .gap(px(10.0))
        .p(px(20.0))
        .bg(rgb(BACKGROUND))
        .text_color(rgb(TEXT))
        .child(opponent)
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .items_center()
                .rounded(px(6.0))
                .bg(rgb(HEADER_BACKGROUND))
                .px_3()
                .py_2()
                .child(format!("Turn {} — {:?}", board.turn_number, board.step))
                .child(format!(
                    "Active: {}",
                    BoardView::label_for(board, board.active_player)
                ))
                .child(format!(
                    "Priority: {}",
                    board.priority_player.map_or_else(
                        || "none".to_owned(),
                        |entity| BoardView::label_for(board, entity)
                    )
                )),
        )
        .child(active)
}

// no test_usage necessary
