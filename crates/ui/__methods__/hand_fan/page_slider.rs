use gpui::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, rgb,
};

use crate::views::{self, STACK_BACKGROUND};

pub fn page_slider(view: &views::HandFan, cx: &Context<views::HandFan>) -> AnyElement {
    let total = view.cards.len();
    let visible = views::HandFan::visible_count(total);
    let range = views::HandFan::visible_range(view.offset, total);
    let shown_end = range.start.saturating_add(visible);
    let fan_id = view.player.to_bits();
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .id(("hand-fan-slider", fan_id))
        .child(
            div()
                .px_2()
                .rounded(px(4.0))
                .bg(rgb(STACK_BACKGROUND))
                .id(("hand-fan-prev", fan_id))
                .on_click(
                    cx.listener(|fan: &mut views::HandFan, _: &ClickEvent, _, cx| {
                        fan.scroll_by(-1);
                        cx.notify();
                    }),
                )
                .child("‹"),
        )
        .child(view.slider_track(cx))
        .child(
            div()
                .px_2()
                .rounded(px(4.0))
                .bg(rgb(STACK_BACKGROUND))
                .id(("hand-fan-next", fan_id))
                .on_click(
                    cx.listener(|fan: &mut views::HandFan, _: &ClickEvent, _, cx| {
                        fan.scroll_by(1);
                        cx.notify();
                    }),
                )
                .child("›"),
        )
        .child(div().text_xs().child(format!(
            "{}–{} of {total}",
            range.start.saturating_add(1),
            shown_end
        )))
        .into_any_element()
}

// no test_usage necessary
