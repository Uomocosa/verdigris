use gpui::{
    AnyElement, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::constants;
use crate::views;

pub fn info_button(on_click: views::ClickHandler) -> AnyElement {
    div()
        .id("about-button")
        .absolute()
        .top(px(views::INFO_BUTTON_TOP))
        .right(px(views::INFO_BUTTON_RIGHT))
        .w(px(views::INFO_BUTTON_DIAMETER))
        .h(px(views::INFO_BUTTON_DIAMETER))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(views::INFO_BUTTON_DIAMETER * 0.5))
        .bg(rgba(views::PLATE_BACKGROUND))
        .border_1()
        .border_color(rgba(views::GOLD_RIM))
        .hover(|style| style.border_color(rgba(views::GOLD_SOLID)))
        .text_color(rgb(constants::TEXT))
        .text_size(px(14.0))
        .font_weight(FontWeight::SEMIBOLD)
        .on_click(
            move |event: &ClickEvent, window: &mut Window, cx: &mut gpui::App| {
                on_click(event, window, cx);
            },
        )
        .child("i")
        .into_any_element()
}

// no test_usage necessary
