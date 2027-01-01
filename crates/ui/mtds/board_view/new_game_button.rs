use gpui::{
    AnyElement, BoxShadow, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, rgb,
    rgba,
};

use crate::layout;
use crate::views;

pub fn new_game_button(on_click: views::ClickHandler, layout: &layout::BoardLayout) -> AnyElement {
    let rect = layout.new_game_button_rect();
    let scale = layout.scale;
    let label = "New game";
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
        .rounded(px(8.0 * scale))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(rgb(views::QUIET_FROM), 0.0),
            linear_color_stop(rgb(views::QUIET_TO), 1.0),
        ))
        .shadow(vec![
            BoxShadow::new(px(0.0), px(2.0 * scale), rgba(views::CARD_SHADOW).into())
                .blur_radius(px(6.0 * scale)),
            BoxShadow::new(px(0.0), px(1.5 * scale), rgba(0xffff_ff45).into()).inset(),
        ])
        .font_family("Inter")
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(0x00ff_ffff))
        .text_size(px(views::ActionBar::quiet_text_size(
            label, rect.width, scale,
        )))
        .text_center()
        .px(px(8.0 * scale))
        .on_click(
            move |event: &ClickEvent, window: &mut Window, cx: &mut gpui::App| {
                on_click(event, window, cx);
            },
        )
        .child(label)
        .into_any_element()
}

// no test_usage necessary
