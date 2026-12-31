use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px};

use crate::CardVisibility;
use crate::layout;
use crate::views::{HandFan, PlayerArea};

pub fn render_once_render(view: PlayerArea, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let layout = view.layout.clone();
    let rows = view.battlefield_rows(&layout, window.scale_factor());
    let avatar = view.avatar();
    let avatar_rect = layout.avatar_rect(view.is_opponent);
    let pile_rect = layout.pile_rect(view.is_opponent, false);
    let piles = view.piles();
    let scale_factor = window.scale_factor();
    let hidden_strip = view.is_opponent.then(|| view.hidden_hand_strip(scale_factor));
    let PlayerArea {
        player,
        hand,
        is_opponent,
        on_card_click,
        on_hover,
        on_press,
        hidden,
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
        let press = on_press.clone();
        let hand_fan = window.use_keyed_state(("hand-fan", player), cx, move |_, _| HandFan {
            cards: Vec::new(),
            player,
            on_card_click: resolver,
            hovered: None,
            on_hover: hover,
            on_press: press,
            entering: Vec::new(),
            hidden: Vec::new(),
            scale: fan_layout.scale,
            card_height_design: fan_layout.hand_card_height_design,
            hover_scale: fan_layout.hand_hover_scale,
            hover_lift_design: fan_layout.hand_hover_lift_design,
        });
        hand_fan.update(cx, |fan, cx| {
            fan.player = player;
            fan.on_card_click = on_card_click;
            fan.on_hover = on_hover;
            fan.on_press = on_press;
            fan.scale = layout.scale;
            fan.card_height_design = layout.hand_card_height_design;
            fan.hover_scale = layout.hand_hover_scale;
            fan.hover_lift_design = layout.hand_hover_lift_design;
            fan.hidden = hidden.clone();
            if fan.cards != hand {
                fan.retarget(hand.clone());
                cx.notify();
            }
        });
        let shown = hand.iter().filter(|card| card.visibility != CardVisibility::Hidden).count();
        let centre_x = match layout.orientation {
            layout::Orientation::Landscape => layout::BOARD_CENTRE_X,
            layout::Orientation::Portrait => layout::PORTRAIT_BOARD_CENTRE_X,
        };
        let strip_left = if shown > 0 {
            layout.hand_card_rect(0, shown).x
        } else {
            layout
                .point(
                    layout.hand_card_width_design.mul_add(-0.5, centre_x),
                    0.0,
                    layout::HorizontalAnchor::Centre,
                    layout::VerticalAnchor::Top,
                )
                .x
        };
        let strip_top = layout
            .point(
                0.0,
                layout.hand_top_design,
                layout::HorizontalAnchor::Left,
                layout::VerticalAnchor::Bottom,
            )
            .y;
        root = root.child(div().absolute().left(px(strip_left)).top(px(strip_top)).child(hand_fan));
    }
    root.into_any_element()
}

// no test_usage necessary
