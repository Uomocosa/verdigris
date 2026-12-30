use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};

use crate::CardSnapshot;
use crate::CardVisibility;
use crate::cards;
use crate::constants;
use crate::views;

pub fn scaled_card_face(
    card: &CardSnapshot,
    scale: f32,
    card_height_design: f32,
    on_click: Option<views::ClickHandler>,
    scale_factor: f32,
    renderer: &gpui::SvgRenderer,
) -> AnyElement {
    let width = card_height_design * views::CARD_ASPECT * scale;
    let mut stack = div().relative().w(px(width)).h(px(card_height_design * scale));
    if card.visibility == CardVisibility::Front {
        let symbols = card.cost_now.clone().unwrap_or_else(|| card.mana_cost());
        stack = stack.child(
            cards::HandCard {
                card: card.clone(),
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
                .element(renderer, scale_factor),
            );
        }
    } else {
        let back = div()
            .id(("fan-card-back", card.entity.to_bits()))
            .w(px(width))
            .h(px(card_height_design * scale))
            .rounded(px(width * constants::CARD_CORNER_RATIO))
            .overflow_hidden()
            .child(views::CountStack::back_layer(
                width * constants::CARD_CORNER_RATIO,
                width,
                card_height_design * scale,
                scale_factor,
            ));
        stack = stack.child(if let Some(on_click) = on_click {
            back.on_click(
                move |event: &ClickEvent, window: &mut Window, app: &mut App| {
                    on_click(event, window, app);
                },
            )
        } else {
            back
        });
    }
    stack.into_any_element()
}

// no test_usage necessary
