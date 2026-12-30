use gpui::{FontWeight, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::BoardSnapshot;
use crate::BoardView;
use crate::constants;
use crate::layout;
use crate::views::{self, ActionBar, CREAM_TEXT};

const MARKS_PADDING_X: f32 = 22.0;

pub fn phase_bar(
    board: &BoardSnapshot,
    toast: Option<String>,
    action_bar: views::ActionBar,
    layout: &layout::BoardLayout,
) -> Vec<gpui::AnyElement> {
    let scale = layout.scale;
    let (main_label, main_handler) = action_bar.primary_action();
    let ActionBar {
        can_attack,
        on_next,
        on_attack,
        ..
    } = action_bar;
    let mut parts: Vec<gpui::AnyElement> = Vec::new();
    let prompt = BoardView::choice_label(board).unwrap_or_default();
    if !prompt.is_empty() {
        parts.push(BoardView::plate_line(
            prompt,
            constants::CHOICE_TEXT,
            layout.prompt_rect(),
            layout,
        ));
    }
    let notice = toast.unwrap_or_default();
    if !notice.is_empty() {
        parts.push(BoardView::plate_line(
            notice,
            CREAM_TEXT,
            layout.toast_rect(),
            layout,
        ));
    }
    let turn_rect = layout.turn_text_rect();
    let lit = BoardView::lit_phase(board.step);
    let marks = BoardView::marks_rect(turn_rect, scale, layout.orientation);
    parts.push(
        div()
            .absolute()
            .left(px(marks.x))
            .top(px(marks.y))
            .w(px(marks.width))
            .h(px(marks.height))
            .px(px(MARKS_PADDING_X * scale))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .children((0..5).map(|index| BoardView::phase_mark(index, index == lit, scale)))
            .into_any_element(),
    );
    parts.push(
        div()
            .absolute()
            .left(px(turn_rect.x))
            .top(px(turn_rect.y))
            .w(px(turn_rect.width))
            .h(px(turn_rect.height))
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .font_family("Inter")
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(13.0 * scale))
            .text_color(rgb(CREAM_TEXT))
            .child(format!(
                "Turn {} \u{00b7} {}",
                board.turn_number,
                BoardView::step_label(board.step)
            ))
            .into_any_element(),
    );
    parts.push(ActionBar::primary_button(
        main_label,
        main_handler,
        layout.main_button_rect(),
        scale,
    ));
    parts.push(ActionBar::quiet_button(
        "Pass until something happens",
        on_next,
        layout.pass_button_rect(),
        scale,
    ));
    parts.push(ActionBar::quiet_button(
        "Attack with all",
        on_attack.filter(|_| can_attack),
        layout.attack_button_rect(),
        scale,
    ));
    parts
}

// no test_usage necessary
