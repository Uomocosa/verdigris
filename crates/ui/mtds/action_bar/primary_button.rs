use gpui::{
    AnyElement, BoxShadow, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, rgb,
    rgba,
};

use crate::layout;
use crate::views::{
    ACTIONABLE_GLOW, CARD_SHADOW, ClickHandler, PRIMARY_FROM, PRIMARY_GLOW_BLUR,
    PRIMARY_GLOW_SPREAD, PRIMARY_TO,
};

pub fn primary_button(
    label: &'static str,
    handler: Option<ClickHandler>,
    has_priority: bool,
    rect: layout::Rect,
    scale: f32,
) -> AnyElement {
    let mut shadow = vec![
        BoxShadow::new(px(0.0), px(6.0 * scale), rgba(CARD_SHADOW).into())
            .blur_radius(px(14.0 * scale)),
    ];
    if has_priority {
        shadow.insert(
            0,
            BoxShadow::new(px(0.0), px(0.0), rgba(ACTIONABLE_GLOW).into())
                .blur_radius(px(PRIMARY_GLOW_BLUR * scale))
                .spread_radius(px(PRIMARY_GLOW_SPREAD * scale)),
        );
    }
    let button = div()
        .id("primary-action")
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.width))
        .h(px(rect.height))
        .rounded(px(12.0 * scale))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(rgb(PRIMARY_FROM), 0.0),
            linear_color_stop(rgb(PRIMARY_TO), 1.0),
        ))
        .shadow(shadow)
        .flex()
        .items_center()
        .justify_center()
        .text_color(rgb(0x00ff_ffff))
        .text_size(px(23.0 * scale))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label);
    if let Some(handler) = handler {
        button
            .on_click(
                move |event: &ClickEvent, window: &mut Window, app: &mut gpui::App| {
                    handler(event, window, app);
                },
            )
            .into_any_element()
    } else {
        button.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use crate::layout;

    use super::primary_button;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let rect = layout.main_button_rect();
        let _ = primary_button("Pass", None, false, rect, 1.0);
        assert_eq!(rect.width, 194.0);
    }
}
