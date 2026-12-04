use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::CardSnapshot;
use crate::CardVisibility;
use crate::cards;
use crate::views;

pub fn scaled_card_face(
    card: &CardSnapshot,
    scale: f32,
    on_click: Option<views::ClickHandler>,
) -> AnyElement {
    let width = views::HAND_CARD_HEIGHT * views::CARD_ASPECT * scale;
    let mut stack = div().relative().w(px(width)).h(px(views::HAND_CARD_HEIGHT * scale));
    if card.visibility == CardVisibility::Front {
        let symbols = card.mana_cost();
        stack = stack.child(
            cards::HandCard {
                card: card.clone(),
                mana_symbols: symbols.clone(),
                width,
                on_click: on_click.clone(),
            }
            .into_any_element(),
        );
        if !symbols.is_empty() {
            stack = stack.child(
                cards::CostPlate {
                    width,
                    mana_symbols: symbols,
                }
                .element(),
            );
        }
    } else {
        stack = stack.child(
            views::CardView {
                card: card.clone(),
                face: views::CardFace::Back,
                on_click,
            }
            .into_any_element(),
        );
    }
    stack.into_any_element()
}

// no test_usage necessary
