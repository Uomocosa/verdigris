use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, ScrollEvent, Styled, Window, div, px,
};

use crate::views;

pub fn render(
    view: &views::HandFan,
    _window: &mut Window,
    cx: &Context<views::HandFan>,
) -> impl IntoElement {
    let total = view.cards.len();
    let visible = views::HandFan::visible_count(total);
    let mut root = div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .id(("hand-fan", view.player.to_bits()))
        .child(div().text_sm().child(format!("Hand ({total})")))
        .child(view.fan_strip(cx));
    if total > visible {
        root = root.child(view.page_slider(cx));
    }
    root.on_scroll(
        cx.listener(|fan: &mut views::HandFan, event: &ScrollEvent, _, cx| {
            let step = views::HandFan::scroll_step(&event.delta);
            if step != 0 {
                fan.scroll_by(step);
                cx.notify();
            }
        }),
    )
}

// no test_usage necessary
