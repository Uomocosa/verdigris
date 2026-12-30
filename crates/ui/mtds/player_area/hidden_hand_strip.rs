use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::CardVisibility;
use crate::cards;
use crate::constants;
use crate::layout;
use crate::views::{BADGE_BACKGROUND, CARD_BORDER, CREAM_TEXT, CountStack, PlayerArea};

pub fn hidden_hand_strip(area: &PlayerArea, scale_factor: f32) -> AnyElement {
    let layout = &area.layout;
    let shown: Vec<_> =
        area.hand.iter().filter(|card| card.visibility != CardVisibility::Hidden).collect();
    let count = shown.len();
    if count == 0 {
        return div()
            .relative()
            .w(px(layout::OPPONENT_HAND_CARD_WIDTH * layout.scale))
            .h(px(layout::OPPONENT_HAND_CARD_HEIGHT * layout.scale))
            .into_any_element();
    }
    let first = layout.opponent_hand_card_rect(0, count);
    let last = layout.opponent_hand_card_rect(count.saturating_sub(1), count);
    let strip_width = last.x + last.width - first.x;
    let card_width = layout::OPPONENT_HAND_CARD_WIDTH * layout.scale;
    let card_height = layout::OPPONENT_HAND_CARD_HEIGHT * layout.scale;
    div()
        .relative()
        .w(px(strip_width))
        .h(px(card_height))
        .children(shown.iter().enumerate().map(|(index, card)| {
            let rect = layout.opponent_hand_card_rect(index, count);
            let left = rect.x - first.x;
            let face = match card.visibility {
                CardVisibility::Front => div()
                    .absolute()
                    .left(px(left))
                    .top(px(0.0))
                    .child(cards::HandCard {
                        card: (*card).clone(),
                        width: card_width,
                        on_click: None,
                    })
                    .into_any_element(),
                CardVisibility::Back => div()
                    .absolute()
                    .left(px(left))
                    .top(px(0.0))
                    .w(px(card_width))
                    .h(px(card_height))
                    .rounded(px(card_width * constants::CARD_CORNER_RATIO))
                    .overflow_hidden()
                    .border(px(1.0))
                    .border_color(rgb(CARD_BORDER))
                    .child(CountStack::back_layer(
                        card_width * constants::CARD_CORNER_RATIO,
                        card_width,
                        card_height,
                        scale_factor,
                    ))
                    .into_any_element(),
                CardVisibility::Hidden => div().into_any_element(),
            };
            if area.hidden.contains(&card.entity) {
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(0.0))
                    .opacity(0.0)
                    .child(face)
                    .into_any_element()
            } else {
                face
            }
        }))
        .child(
            div()
                .absolute()
                .left(px(18.0 * layout.scale))
                .top(px(76.0 * layout.scale))
                .h(px(20.0 * layout.scale))
                .rounded(px(5.0 * layout.scale))
                .bg(rgba(BADGE_BACKGROUND))
                .border(px(layout.scale))
                .border_color(rgb(constants::BRASS))
                .px(px(6.0 * layout.scale))
                .flex()
                .items_center()
                .font_family("Inter")
                .font_weight(FontWeight::BOLD)
                .text_size(px(12.0 * layout.scale))
                .text_color(rgb(CREAM_TEXT))
                .child(format!("{count}")),
        )
        .into_any_element()
}

// no test_usage necessary
