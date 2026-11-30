use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px, rgb};
use verdigris_rule_engine::BATTLEFIELD;

use crate::views::{CardFace, CountStack, HandFan, LIFE_BADGE_BACKGROUND, PlayerArea, ZoneRow};

pub fn render_once_render(view: PlayerArea, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let hidden_hand = view.hidden_hand_strip();
    let PlayerArea {
        player,
        label,
        life,
        library_count,
        graveyard_count,
        graveyard_top,
        battlefield,
        hand,
        is_opponent,
        on_card_click,
    } = view;
    let resolver = on_card_click.clone();
    let battlefield_clicks = on_card_click.clone();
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
    let battlefield_row = ZoneRow {
        label: "Battlefield".to_owned(),
        cards: battlefield,
        face: CardFace::Field,
        player,
        zone: BATTLEFIELD,
        on_card_click: battlefield_clicks,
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
                    .child(library)
                    .child(graveyard),
            )
            .child(battlefield_row)
    } else {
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
                    .child(battlefield_row),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(library)
                    .child(graveyard)
                    .child(hand_fan),
            )
    }
}

// no test_usage necessary
