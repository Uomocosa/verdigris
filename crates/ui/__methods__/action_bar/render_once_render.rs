use gpui::{
    App, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window, div, px, rgb,
};

use crate::constants::{HEADER_BACKGROUND, TEXT};
use crate::views::{ActionBar, ClickHandler};

pub fn render_once_render(
    view: ActionBar,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let button = |label: &'static str, handler: Option<ClickHandler>| {
        let element = div()
            .rounded(px(6.0))
            .bg(rgb(HEADER_BACKGROUND))
            .text_color(rgb(TEXT))
            .px_3()
            .py_1()
            .child(label.to_owned())
            .id(label);
        if let Some(handler) = handler {
            element.on_click(handler)
        } else {
            element.opacity(0.4)
        }
    };
    div()
        .flex()
        .flex_row()
        .justify_center()
        .items_center()
        .gap_2()
        .child(button("Pass priority", view.on_pass))
        .child(button("Pass until something happens", view.on_next))
        .child(button(
            "Attack with all",
            if view.can_attack {
                view.on_attack
            } else {
                None
            },
        ))
        .child(button("New game", view.on_new_game))
}

// no test_usage necessary
