use gpui::{Context, InteractiveElement, IntoElement, ParentElement, Styled, Window, div, px};

use crate::views;

pub fn render(
    view: &views::HandFan,
    window: &Window,
    cx: &Context<views::HandFan>,
) -> impl IntoElement {
    let scale_factor = window.scale_factor();
    let renderer = cx.svg_renderer();
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .id(("hand-fan", view.player.to_bits()))
        .child(view.fan_strip(cx, scale_factor, &renderer))
}

// no test_usage necessary
