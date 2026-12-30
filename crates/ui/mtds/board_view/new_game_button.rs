use gpui::{
    AnyElement, ClickEvent, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::constants;
use crate::layout;
use crate::views;

pub fn new_game_button(on_click: views::ClickHandler, layout: &layout::BoardLayout) -> AnyElement {
    let rect = layout.new_game_button_rect();
    div()
        .id("new-game-button")
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.width))
        .h(px(rect.height))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0 * layout.scale))
        .bg(rgba(views::PLATE_BACKGROUND))
        .border_1()
        .border_color(rgba(views::GOLD_RIM))
        .hover(|style| style.border_color(rgba(views::GOLD_SOLID)))
        .text_color(rgb(constants::TEXT))
        .text_size(px(12.5 * layout.scale))
        .on_click(
            move |event: &ClickEvent, window: &mut Window, cx: &mut gpui::App| {
                on_click(event, window, cx);
            },
        )
        .child("New game")
        .into_any_element()
}

// no test_usage necessary
