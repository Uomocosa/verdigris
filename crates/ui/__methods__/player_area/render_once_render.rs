use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px, rgb};

use crate::BoardLayout;
use crate::views::{CountStack, HandFan, LIFE_BADGE_BACKGROUND, PlayerArea};

pub fn render_once_render(view: PlayerArea, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let viewport = window.viewport_size();
    let layout = BoardLayout::from_viewport(f32::from(viewport.width), f32::from(viewport.height));
    let available = (f32::from(viewport.width) - 64.0).max(1.0);
    let rows = view.battlefield_rows(&layout, available);
    let hidden_hand = if view.is_opponent {
        view.hidden_hand_strip()
    } else {
        div().into_any_element()
    };
    let PlayerArea {
        player,
        label,
        life,
        library_count,
        graveyard_count,
        graveyard_top,
        hand,
        is_opponent,
        on_card_click,
        ..
    } = view;
    let life_badge = div()
        .rounded(px(12.0))
        .bg(rgb(LIFE_BADGE_BACKGROUND))
        .px_3()
        .py_1()
        .text_sm()
        .child(format!("{label} · {life} life"));
    let library = CountStack {
        label: "Library".to_owned(),
        count: library_count,
        top: None,
    };
    let graveyard = CountStack {
        label: "Graveyard".to_owned(),
        count: graveyard_count,
        top: graveyard_top,
    };
    if is_opponent {
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(life_badge)
                    .child(hidden_hand)
                    .child(div().flex_1())
                    .child(library)
                    .child(graveyard),
            )
            .children(rows)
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
            });
        hand_fan.update(cx, |fan, cx| {
            fan.player = player;
            fan.on_card_click = on_card_click;
            if fan.cards != hand {
                fan.retarget(hand);
                cx.notify();
            }
        });
        div().flex().flex_col().gap(px(4.0)).children(rows).child(
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap_2()
                .child(div().flex().flex_col().gap_2().child(life_badge).child(
                    div().flex().flex_row().items_center().gap_2().child(library).child(graveyard),
                ))
                .child(div().flex().flex_1().flex_row().justify_center().child(hand_fan)),
        )
    }
}

// no test_usage necessary
