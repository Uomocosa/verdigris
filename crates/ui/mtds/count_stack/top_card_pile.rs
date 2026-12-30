use gpui::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};

use crate::CardSnapshot;
use crate::cards;
use crate::views::{CountStack, HandFan, PILE_STACK_OFFSET};

pub fn top_card_pile(
    stack: &CountStack,
    card: &CardSnapshot,
    card_width: f32,
    corner_radius: f32,
    pad: f32,
    underlayers: usize,
    scale_factor: f32,
) -> AnyElement {
    let entity = card.entity;
    let hovered = stack.on_hover.clone();
    div()
        .w(px(card_width + pad))
        .h(px(stack.card_height + pad))
        .relative()
        .id(("graveyard-top", entity.to_bits()))
        .on_hover(
            move |is_hovered: &bool, window: &mut Window, cx: &mut App| {
                if let Some(report) = hovered.as_ref() {
                    let next = is_hovered.then_some(entity);
                    report(&next, window, cx);
                }
            },
        )
        .children((0..underlayers).map(|index| {
            let shift = PILE_STACK_OFFSET * stack.card_height / 90.0 * HandFan::scalar_count(index);
            div()
                .absolute()
                .left(px(shift))
                .top(px(shift))
                .w(px(card_width))
                .h(px(stack.card_height))
                .rounded(px(corner_radius))
                .overflow_hidden()
                .child(CountStack::back_layer(
                    corner_radius,
                    card_width,
                    stack.card_height,
                    scale_factor,
                ))
        }))
        .child(
            div()
                .absolute()
                .left(px(pad))
                .top(px(pad))
                .w(px(card_width))
                .h(px(stack.card_height))
                .child(cards::HandCard {
                    card: card.clone(),
                    width: card_width,
                    on_click: None,
                }),
        )
        .child(stack.count_badge())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::layout::HAND_CARD_HEIGHT_DESIGN as HAND_CARD_HEIGHT;
    use crate::testing;

    use super::top_card_pile;

    #[test]
    fn test_usage() {
        let stack = testing::count_stack_for_preview("Graveyard", 3);
        let card =
            testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedGrizzlyBears);
        top_card_pile(&stack, &card, HAND_CARD_HEIGHT, 8.0, 5.0, 2, 1.0);
        assert_eq!(stack.label, "Graveyard");
        assert_eq!(stack.count, 3);
    }
}
