use gpui::{
    AnyElement, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::layout;
use crate::views::{
    ActionBar, ClickHandler, PRIMARY_FROM, PRIMARY_HOVER_FROM, PRIMARY_HOVER_TO, PRIMARY_TO,
};

pub fn primary_button(
    label: String,
    handler: Option<ClickHandler>,
    rect: layout::Rect,
    scale: f32,
) -> AnyElement {
    let enabled = ActionBar::clickable(handler.as_ref());
    let mut button = div()
        .id("primary-action")
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.width))
        .h(px(rect.height))
        .rounded(px(12.0 * scale))
        .bg(ActionBar::main_gradient(PRIMARY_FROM, PRIMARY_TO))
        .shadow(ActionBar::button_shadows(scale, false))
        .flex()
        .items_center()
        .justify_center()
        .font_family("Alegreya")
        .text_color(rgb(0x00ff_ffff))
        .text_size(px(23.0 * scale))
        .font_weight(FontWeight::EXTRA_BOLD)
        .child(label);
    if enabled {
        let pressed_shadow = ActionBar::button_shadows(scale, true);
        button = button
            .hover(|style| {
                style.bg(ActionBar::main_gradient(
                    PRIMARY_HOVER_FROM,
                    PRIMARY_HOVER_TO,
                ))
            })
            .active(|style| style.mt(px(scale)).shadow(pressed_shadow))
            .on_click(
                move |event: &ClickEvent, window: &mut Window, app: &mut gpui::App| {
                    if let Some(handler) = handler.as_ref() {
                        handler(event, window, app);
                    }
                },
            );
    }
    button.opacity(ActionBar::opacity_of(enabled)).into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::layout;

    use super::primary_button;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let rect = layout.main_button_rect();
        let _ = primary_button("Pass".to_owned(), None, rect, 1.0);
        assert_eq!(rect.width, 194.0);
    }
}
