use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px, rgb};

use crate::views::{CARD_BORDER, CountStack, STACK_BACKGROUND};

pub fn render_once_render(
    view: CountStack,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    div()
        .w(px(80.0))
        .h(px(80.0))
        .flex()
        .flex_col()
        .justify_between()
        .rounded(px(4.0))
        .border_1()
        .border_color(rgb(CARD_BORDER))
        .bg(rgb(STACK_BACKGROUND))
        .p(px(4.0))
        .child(div().text_xs().child(view.label))
        .child(div().text_sm().justify_end().child(format!("{}", view.count)))
}

// no test_usage necessary
