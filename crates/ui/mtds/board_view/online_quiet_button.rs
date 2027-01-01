use gpui::{
    AnyElement, BoxShadow, FontWeight, IntoElement, ParentElement, Styled, div, linear_color_stop,
    linear_gradient, px, rgb, rgba,
};

use crate::views;

pub fn online_quiet_button(label: &str, width: f32, height: f32) -> AnyElement {
    div()
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(rgb(views::QUIET_FROM), 0.0),
            linear_color_stop(rgb(views::QUIET_TO), 1.0),
        ))
        .shadow(vec![
            BoxShadow::new(px(0.0), px(2.0), rgba(views::CARD_SHADOW).into()).blur_radius(px(6.0)),
            BoxShadow::new(px(0.0), px(1.5), rgba(0xffff_ff45).into()).inset(),
        ])
        .font_family("Inter")
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(13.0))
        .text_color(rgb(0x00ff_ffff))
        .child(label.to_owned())
        .into_any_element()
}

// no test_usage necessary
