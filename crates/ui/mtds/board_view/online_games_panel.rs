use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::BoardView;
use crate::layout;
use crate::views;

const ROW_H: f32 = 60.0;
const EMPTY_H: f32 = 42.0;

pub fn online_games_panel(
    snapshot: &views::OnlineSnapshot,
    layout: &views::OnlineStartLayout,
) -> AnyElement {
    let games_inner_w = 2.0_f32.mul_add(-layout.pad_x, layout.games_w);
    let mut panel = BoardView::online_panel(layout::Rect {
        x: layout.games_x,
        y: layout.games_y,
        width: layout.games_w,
        height: layout.games_h,
    })
    .flex()
    .flex_col()
    .px(px(layout.pad_x))
    .py(px(layout.pad_y))
    .child(BoardView::online_heading("Waiting for a player"))
    .child(BoardView::online_spacer(14.0));
    if snapshot.waiting_games.is_empty() {
        return panel
            .child(
                div()
                    .h(px(EMPTY_H))
                    .flex()
                    .items_center()
                    .font_family("Inter")
                    .text_size(px(13.0))
                    .text_color(rgba(views::TEXT_SUBDUED))
                    .child("No game is waiting. Create one."),
            )
            .into_any_element();
    }
    for game in &snapshot.waiting_games {
        let text = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .font_family("Inter")
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(15.0))
                    .text_color(rgb(views::CREAM_TEXT))
                    .child(game.code.clone()),
            )
            .child(
                div()
                    .font_family("Inter")
                    .text_size(px(12.0))
                    .text_color(rgba(views::TEXT_SUBDUED))
                    .child(game.format.clone()),
            );
        panel = panel.child(
            div()
                .w(px(games_inner_w))
                .h(px(ROW_H))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .border_t(px(1.0))
                .border_color(rgba(views::TEXT_BORDER))
                .child(text)
                .child(BoardView::online_quiet_button("Join", 64.0, layout.join_h)),
        );
    }
    panel.into_any_element()
}

// no test_usage necessary
