use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px};

use crate::CardVisibility;
use crate::layout;
use crate::views::{HandFan, PlayerArea};

pub fn render_once_render(view: PlayerArea, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let layout = view.layout.clone();
    let rows = view.battlefield_rows(&layout);
    let avatar = view.avatar();
    let avatar_rect = layout.avatar_rect(view.is_opponent);
    let pile_rect = layout.pile_rect(view.is_opponent, false);
    let piles = view.piles();
    let hidden_strip = view.is_opponent.then(|| view.hidden_hand_strip());
    let PlayerArea {
        player,
        hand,
        is_opponent,
        on_card_click,
        on_hover,
        ..
    } = view;

    let mut root = div()
        .relative()
        .size_full()
        .overflow_hidden()
        .children(rows)
        .child(div().absolute().left(px(pile_rect.x)).top(px(pile_rect.y)).child(piles))
        .child(div().absolute().left(px(avatar_rect.x)).top(px(avatar_rect.y)).child(avatar));

    if is_opponent {
        let shown = hand.iter().filter(|card| card.visibility != CardVisibility::Hidden).count();
        if shown > 0 {
            let first = layout.opponent_hand_card_rect(0, shown);
            root = root.child(
                div()
                    .absolute()
                    .left(px(first.x))
                    .top(px(first.y))
                    .child(hidden_strip.unwrap_or_else(|| div().into_any_element())),
            );
        }
    } else {
        let fan_layout = layout.clone();
        let resolver = on_card_click.clone();
        let hover = on_hover.clone();
        let hand_fan =
            window.use_keyed_state(("hand-fan", player.to_bits()), cx, move |_, _| HandFan {
                cards: Vec::new(),
                offset: 0,
                player,
                on_card_click: resolver,
                hovered: None,
                on_hover: hover,
                entering: Vec::new(),
                visible_max: fan_layout.hand_visible_max,
                scale: fan_layout.scale,
            });
        hand_fan.update(cx, |fan, cx| {
            fan.player = player;
            fan.on_card_click = on_card_click;
            fan.on_hover = on_hover;
            fan.visible_max = layout.hand_visible_max;
            fan.scale = layout.scale;
            if fan.cards != hand {
                fan.retarget(hand.clone());
                cx.notify();
            }
        });
        let shown = hand.iter().filter(|card| card.visibility != CardVisibility::Hidden).count();
        let visible = shown.min(layout.hand_visible_max);
        let strip_left = if visible > 0 {
            layout.hand_card_rect(0, visible).x
        } else {
            layout
                .point(
                    layout::HAND_CARD_WIDTH_DESIGN.mul_add(-0.5, layout::BOARD_CENTRE_X),
                    0.0,
                    layout::HorizontalAnchor::Centre,
                    layout::VerticalAnchor::Top,
                )
                .x
        };
        let strip_top = layout
            .point(
                0.0,
                layout::HAND_TOP_DESIGN,
                layout::HorizontalAnchor::Left,
                layout::VerticalAnchor::Bottom,
            )
            .y;
        root = root.child(div().absolute().left(px(strip_left)).top(px(strip_top)).child(hand_fan));
    }
    root.into_any_element()
}

// no test_usage necessary
