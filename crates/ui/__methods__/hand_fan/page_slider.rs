use gpui::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, rgb,
};

use crate::constants;
use crate::views::{self, HAND_FAN_TRACK_WIDTH, STACK_BACKGROUND};

pub fn page_slider(view: &views::HandFan, cx: &Context<views::HandFan>) -> AnyElement {
    let total = view.cards.len();
    let visible = views::HandFan::visible_count(total);
    let range = views::HandFan::visible_range(view.offset, total);
    let page = isize::try_from(visible).unwrap_or(isize::MAX);
    let (thumb_width, thumb_left) =
        views::HandFan::thumb_geometry(HAND_FAN_TRACK_WIDTH, view.offset, total);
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
        .child(
            div()
                .relative()
                .w(px(HAND_FAN_TRACK_WIDTH))
                .h(px(12.0))
                .rounded(px(6.0))
                .bg(rgb(STACK_BACKGROUND))
                .id(("hand-fan-track", fan_id))
                .child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .w(px(thumb_left))
                        .id(("hand-fan-page-back", fan_id))
                        .on_click(cx.listener(
                            move |fan: &mut views::HandFan, _: &ClickEvent, _, cx| {
                                fan.scroll_by(page.wrapping_neg());
                                cx.notify();
                            },
                        )),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(thumb_left))
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .w(px(thumb_width))
                        .rounded(px(6.0))
                        .bg(rgb(constants::TEXT)),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(thumb_left + thumb_width))
                        .right(px(0.0))
                        .top(px(0.0))
                        .bottom(px(0.0))
                        .id(("hand-fan-page-forward", fan_id))
                        .on_click(cx.listener(
                            move |fan: &mut views::HandFan, _: &ClickEvent, _, cx| {
                                fan.scroll_by(page);
                                cx.notify();
                            },
                        )),
                ),
        )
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
