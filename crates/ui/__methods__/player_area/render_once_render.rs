use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px};

use crate::BoardLayout;
use crate::layout;
use crate::views::{HandFan, PlayerArea};

pub fn render_once_render(view: PlayerArea, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let viewport = window.viewport_size();
    let layout = BoardLayout::from_viewport(f32::from(viewport.width), f32::from(viewport.height));
    let available = (f32::from(viewport.width) - 64.0).max(1.0);
    let rows_available = view.rows_available_height(&layout, f32::from(viewport.height));
    let rows = view.battlefield_rows(&layout, available, rows_available);
    let hidden_hand = if view.is_opponent {
        view.hidden_hand_strip()
    } else {
        div().into_any_element()
    };
    let life_badge = view.life_badge();
    let piles = view.piles(layout.pile_height);
    let PlayerArea {
        player,
        hand,
        is_opponent,
        on_card_click,
        ..
    } = view;
    if is_opponent {
        div()
            .flex()
            .flex_1()
            .flex_col()
            .gap(px(4.0))
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(life_badge)
                    .child(hidden_hand)
                    .child(div().flex_1())
                    .child(piles),
            )
            .child(div().flex_1())
            .children(rows)
            .into_any_element()
    } else {
        let resolver = on_card_click.clone();
        let hand_fan =
            window.use_keyed_state(("hand-fan", player.to_bits()), cx, move |_, _| HandFan {
                cards: Vec::new(),
                offset: 0,
                player,
                on_card_click: resolver,
                hovered: None,
                entering: Vec::new(),
                visible_max: layout.hand_visible_max,
                fan_width: layout.fan_width,
            });
        hand_fan.update(cx, |fan, cx| {
            fan.player = player;
            fan.on_card_click = on_card_click;
            fan.visible_max = layout.hand_visible_max;
            if fan.cards != hand {
                fan.retarget(hand);
                cx.notify();
            }
        });
        let fan_spot = div().flex().flex_1().flex_row().justify_center().child(hand_fan);
        match layout.orientation {
            layout::Orientation::Landscape => div()
                .flex()
                .flex_1()
                .flex_col()
                .gap(px(4.0))
                .overflow_hidden()
                .children(rows)
                .child(div().flex_1())
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_start()
                        .gap_2()
                        .child(div().flex().flex_col().gap_2().child(life_badge).child(piles))
                        .child(fan_spot),
                )
                .into_any_element(),
            layout::Orientation::Portrait => div()
                .flex()
                .flex_1()
                .flex_col()
                .gap(px(4.0))
                .overflow_hidden()
                .children(rows)
                .child(div().flex_1())
                .child(
                    div().flex().flex_row().items_center().gap_2().child(life_badge).child(piles),
                )
                .child(fan_spot)
                .into_any_element(),
        }
    }
}

// no test_usage necessary
