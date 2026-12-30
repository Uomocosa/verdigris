use gpui::{
    AnyElement, ClickEvent, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::layout;
use crate::views::{ClickHandler, GOLD_RIM, MUTED_TEXT, PLATE_BACKGROUND};

pub fn quiet_button(
    label: &'static str,
    handler: Option<ClickHandler>,
    rect: layout::Rect,
    scale: f32,
) -> AnyElement {
    let element = div()
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.width))
        .h(px(rect.height))
        .rounded(px(8.0 * scale))
        .bg(rgba(PLATE_BACKGROUND))
        .border_1()
        .border_color(rgba(GOLD_RIM))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.5 * scale))
        .text_color(rgb(MUTED_TEXT))
        .child(label)
        .id(label);
    if let Some(handler) = handler {
        element
            .on_click(
                move |event: &ClickEvent, window: &mut Window, app: &mut gpui::App| {
                    handler(event, window, app);
                },
            )
            .into_any_element()
    } else {
        element.opacity(0.45).into_any_element()
    }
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
