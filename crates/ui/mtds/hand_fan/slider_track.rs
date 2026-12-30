use gpui::{
    AnimationExt, AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, ParentElement,
    SpringAnimation, SpringConfig, StatefulInteractiveElement, Styled, div, px, rgb, rgba,
};

use crate::constants;
use crate::views::{self, GOLD_RIM, HAND_FAN_TRACK_WIDTH, PLATE_BACKGROUND};

const FAN_SPRING: SpringConfig = SpringConfig::new(256.0, 32.0, 1.0);

pub fn slider_track(view: &views::HandFan, cx: &Context<views::HandFan>) -> AnyElement {
    let total = view.cards.len();
    let visible = view.page_visible_count(total);
    let page = isize::try_from(visible).unwrap_or(isize::MAX);
    let (thumb_width, thumb_left) = views::HandFan::thumb_geometry(
        HAND_FAN_TRACK_WIDTH * view.scale,
        view.offset,
        total,
        visible,
    );
    let fan_id = view.player.to_bits();
    div()
        .relative()
        .w(px(HAND_FAN_TRACK_WIDTH * view.scale))
        .h(px(12.0))
        .rounded(px(6.0))
        .bg(rgba(PLATE_BACKGROUND))
        .border_1()
        .border_color(rgba(GOLD_RIM))
        .id(("hand-fan-track", fan_id))
        .child(
            div()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .bottom(px(0.0))
                .w(px(thumb_left))
                .id(("hand-fan-page-back", fan_id))
                .on_click(
                    cx.listener(move |fan: &mut views::HandFan, _: &ClickEvent, _, cx| {
                        fan.scroll_by(page.wrapping_neg());
                        cx.notify();
                    }),
                ),
        )
        .child(
            div()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .w(px(thumb_width))
                .rounded(px(6.0))
                .bg(rgb(constants::TEXT))
                .with_spring(
                    ("hand-fan-thumb", fan_id),
                    SpringAnimation::new(FAN_SPRING).to(thumb_left),
                    move |thumb, left| thumb.left(px(left)),
                ),
        )
        .child(
            div()
                .absolute()
                .left(px(thumb_left + thumb_width))
                .right(px(0.0))
                .top(px(0.0))
                .bottom(px(0.0))
                .id(("hand-fan-page-forward", fan_id))
                .on_click(
                    cx.listener(move |fan: &mut views::HandFan, _: &ClickEvent, _, cx| {
                        fan.scroll_by(page);
                        cx.notify();
                    }),
                ),
        )
        .into_any_element()
}

// no test_usage necessary
