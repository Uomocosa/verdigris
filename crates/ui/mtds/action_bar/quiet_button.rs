use gpui::{
    AnyElement, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, rgb,
};

use crate::layout;
use crate::views::{ActionBar, ClickHandler, QUIET_FROM, QUIET_TO};

pub fn quiet_button(
    label: &'static str,
    handler: Option<ClickHandler>,
    rect: layout::Rect,
    scale: f32,
) -> AnyElement {
    let enabled = ActionBar::clickable(handler.as_ref());
    let element = div()
        .id(label)
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.width))
        .h(px(rect.height))
        .rounded(px(8.0 * scale))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(rgb(QUIET_FROM), 0.0),
            linear_color_stop(rgb(QUIET_TO), 1.0),
        ))
        .shadow(ActionBar::quiet_shadows(scale))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .px(px(if scale < 1.0 { 6.0 } else { 8.0 * scale }))
        .font_family("Inter")
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(ActionBar::quiet_text_size(label, rect.width, scale)))
        .text_color(rgb(0x00ff_ffff));
    let mut element = {
        let mut with_lines = element;
        for line in ActionBar::quiet_lines(label, rect.width, scale) {
            with_lines = with_lines.child(line);
        }
        with_lines
    };
    if enabled {
        element = element.on_click(
            move |event: &ClickEvent, window: &mut Window, app: &mut gpui::App| {
                if let Some(handler) = handler.as_ref() {
                    handler(event, window, app);
                }
            },
        );
    }
    element.opacity(ActionBar::opacity_of(enabled)).into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::layout;

    use super::quiet_button;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let rect = layout.pass_button_rect();
        let _ = quiet_button("Pass until something happens", None, rect, 1.0);
        assert_eq!(rect.y, 700.0);
    }
}
