use gpui::{
    AnyElement, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::constants;
use crate::layout;
use crate::views;

pub fn info_button(on_click: views::ClickHandler, layout: &layout::BoardLayout) -> AnyElement {
    let rect = layout.info_button_rect();
    div()
        .id("about-button")
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.width))
        .h(px(rect.height))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(rect.width * 0.5))
        .bg(rgba(views::PLATE_BACKGROUND))
        .border_1()
        .border_color(rgba(views::GOLD_RIM))
        .hover(|style| style.border_color(rgba(views::GOLD_SOLID)))
        .text_color(rgb(constants::TEXT))
        .text_size(px(14.0 * layout.scale))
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
