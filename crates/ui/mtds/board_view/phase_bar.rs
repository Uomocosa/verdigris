use gpui::{IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::BoardSnapshot;
use crate::BoardView;
use crate::constants;
use crate::layout;
use crate::views::{self, ACTIONABLE_GLOW, ActionBar, MUTED_TEXT};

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
        has_priority,
        on_next,
        on_attack,
        ..
    } = action_bar;
    let text_line = |text: String, colour: u32, rect: layout::Rect| {
        div()
            .absolute()
            .left(px(rect.x))
            .top(px(rect.y))
            .w(px(rect.width))
            .h(px(rect.height))
            .text_right()
            .text_size(px(13.0 * scale))
            .text_color(rgb(colour))
            .child(text)
            .into_any_element()
    };
    let mut parts: Vec<gpui::AnyElement> = Vec::new();
    let prompt = BoardView::choice_label(board).unwrap_or_default();
    if !prompt.is_empty() {
        parts.push(text_line(
            prompt,
            constants::CHOICE_TEXT,
            layout.prompt_rect(),
        ));
    }
    let notice = toast.unwrap_or_default();
    if !notice.is_empty() {
        parts.push(text_line(notice, MUTED_TEXT, layout.toast_rect()));
    }
    let dot = if board.priority_player.is_some() {
        div()
            .w(px(6.0 * scale))
            .h(px(6.0 * scale))
            .rounded(px(3.0 * scale))
            .bg(rgba(ACTIONABLE_GLOW))
            .into_any_element()
    } else {
        div().into_any_element()
    };
    let turn_rect = layout.turn_text_rect();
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
            .gap(px(8.0 * scale))
            .text_size(px(13.0 * scale))
            .text_color(rgb(MUTED_TEXT))
            .child(format!(
                "Turn {} \u{00b7} {}",
                board.turn_number,
                BoardView::step_label(board.step)
            ))
            .child(dot)
            .into_any_element(),
    );
    parts.push(ActionBar::primary_button(
        main_label,
        main_handler,
        has_priority,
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
