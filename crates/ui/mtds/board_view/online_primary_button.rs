use gpui::{
    AnyElement, BoxShadow, FontWeight, IntoElement, ParentElement, Styled, div, linear_color_stop,
    linear_gradient, px, rgb, rgba,
};

use crate::views;

pub fn online_primary_button(label: &str) -> AnyElement {
    div()
        .w_full()
        .h(px(50.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(12.0))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(rgb(views::PRIMARY_FROM), 0.0),
            linear_color_stop(rgb(views::PRIMARY_TO), 1.0),
        ))
        .shadow(vec![
            BoxShadow::new(px(0.0), px(5.0), rgba(views::BUTTON_SHADOW).into())
                .blur_radius(px(14.0)),
            BoxShadow::new(px(0.0), px(1.5), rgba(0xffff_ff88).into()).inset(),
        ])
        .font_family("Alegreya")
        .font_weight(FontWeight::EXTRA_BOLD)
        .text_size(px(23.0))
        .text_color(rgb(0x00ff_ffff))
        .child(label.to_owned())
        .into_any_element()
}

// no test_usage necessary
