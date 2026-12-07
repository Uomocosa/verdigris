use gpui::{AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, div, rgba};

use crate::BoardView;
use crate::constants;
use crate::views;

pub fn first_run_overlay(
    view: &BoardView,
    handlers: &views::FirstRunHandlers,
) -> Option<AnyElement> {
    if !view.is_first_run_open {
        return None;
    }
    Some(
        div()
            .id("first-run-scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(constants::WIN_OVERLAY))
            .child(views::FirstRunDialog {
                selected: view.first_run_download,
                on_select: handlers.select.clone(),
                on_continue: handlers.confirm.clone(),
            })
            .into_any_element(),
    )
}

// no test_usage necessary
