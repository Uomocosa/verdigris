use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px};

use crate::BoardLayout;
use crate::views::{AVATAR_BOTTOM_INSET, AVATAR_SIZE, HandFan, OPPONENT_SEAT_TOP, PlayerArea};

pub fn render_once_render(view: PlayerArea, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let viewport = window.viewport_size();
    let layout = BoardLayout::from_viewport(f32::from(viewport.width), f32::from(viewport.height));
    let rows = view.battlefield_rows(&layout);
    let avatar = view.avatar();
    let piles = view.piles(layout.pile_height);
    let opponent_seat = view.opponent_seat();
    let (pile_bottom, fan_drop) = PlayerArea::local_insets(&layout);
    let (avatar_left, fan_shift) = view.local_avatar_insets(&layout, f32::from(viewport.width));
    let PlayerArea {
        player,
        hand,
        is_opponent,
        on_card_click,
        on_hover,
        ..
    } = view;
    if is_opponent {
        div()
            .relative()
            .flex()
            .flex_1()
            .flex_col()
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .right(px(0.0))
                    .top(px(OPPONENT_SEAT_TOP))
                    .flex()
                    .justify_center()
                    .child(opponent_seat),
            )
            .child(div().absolute().right(px(8.0)).top(px(8.0)).child(piles))
            .child(div().h(px(AVATAR_SIZE + 24.0)))
            .child(div().flex_1())
            .children(rows)
            .into_any_element()
    } else {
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
                visible_max: layout.hand_visible_max,
                fan_width: layout.fan_width,
            });
        hand_fan.update(cx, |fan, cx| {
            fan.player = player;
            fan.on_card_click = on_card_click;
            fan.on_hover = on_hover;
            fan.visible_max = layout.hand_visible_max;
            if fan.cards != hand {
                fan.retarget(hand);
                cx.notify();
            }
        });
        let fan_spot = div()
            .relative()
            .left(px(fan_shift))
            .bottom(px(fan_drop))
            .flex()
            .flex_shrink_0()
            .flex_row()
            .justify_center()
            .child(hand_fan);
        div()
            .relative()
            .flex()
            .flex_1()
            .flex_col()
            .overflow_hidden()
            .children(rows)
            .child(div().flex_1())
            .child(
                div()
                    .absolute()
                    .left(px(avatar_left))
                    .bottom(px(AVATAR_BOTTOM_INSET))
                    .child(avatar),
            )
            .child(fan_spot)
            .child(div().absolute().left(px(8.0)).bottom(px(pile_bottom)).child(piles))
            .into_any_element()
    }
}

// no test_usage necessary
