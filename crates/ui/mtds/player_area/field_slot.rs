use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled, Window, div, px, rgb,
};
use verdigris_rule_engine::BATTLEFIELD;

use crate::cards;
use crate::views::{
    CARD_BORDER, CardClickTarget, ClickHandler, CountStack, FIELD_BORDER, FIELD_TILE_HEIGHT,
    FIELD_TILE_RADIUS, FIELD_TILE_WIDTH, HandFan, LIFE_BADGE_BACKGROUND, PlayerArea,
};
use crate::{CardSnapshot, CardVisibility, FieldSlot};

const GROUP_OFFSET: f32 = 5.0;

pub fn field_slot(
    area: &PlayerArea,
    slot: &FieldSlot,
    tile_width: f32,
    tile_height: f32,
) -> AnyElement {
    let click_for = |card: &CardSnapshot| {
        area.on_card_click.as_ref().map(|resolver| {
            let resolver = Rc::clone(resolver);
            let target = CardClickTarget {
                card: card.clone(),
                player: area.player,
                zone: BATTLEFIELD,
            };
            let handler: ClickHandler = Rc::new(
                move |_event: &ClickEvent, window: &mut Window, app: &mut App| {
                    resolver(&target, window, app);
                },
            );
            handler
        })
    };
    let face_for = |card: &CardSnapshot| {
        if card.visibility == CardVisibility::Back {
            let radius = FIELD_TILE_RADIUS * tile_height / FIELD_TILE_HEIGHT;
            div()
                .w(px(tile_width))
                .h(px(tile_height))
                .rounded(px(radius))
                .overflow_hidden()
                .border(px(FIELD_BORDER))
                .border_color(rgb(CARD_BORDER))
                .child(CountStack::back_layer(radius))
                .into_any_element()
        } else {
            cards::BattlefieldCard {
                card: card.clone(),
                width: tile_width,
                height: tile_height,
                on_click: click_for(card),
            }
            .into_any_element()
        }
    };
    let top_entity = match slot {
        FieldSlot::Single(card) | FieldSlot::Group { top: card, .. } => card.entity,
    };
    let hover = area.on_hover.clone();
    let tile = match slot {
        FieldSlot::Single(card) => {
            debug_assert_ne!(card.visibility, CardVisibility::Hidden);
            div().child(face_for(card))
        }
        FieldSlot::Group { top, count } => {
            debug_assert_ne!(top.visibility, CardVisibility::Hidden);
            let underlayers = count.saturating_sub(1).min(2);
            let pad = GROUP_OFFSET * tile_width / FIELD_TILE_WIDTH;
            div()
                .relative()
                .w(px(tile_width + pad))
                .h(px(tile_height + pad))
                .children((0..underlayers).map(|index| {
                    let shift = pad * HandFan::scalar_count(index);
                    div()
                        .absolute()
                        .left(px(shift))
                        .top(px(shift))
                        .w(px(tile_width))
                        .h(px(tile_height))
                        .rounded(px(tile_width * cards::FIELD_FRAME_CORNER_RATIO))
                        .border(px(cards::FIELD_RIM_PX * tile_width / FIELD_TILE_WIDTH))
                        .border_color(rgb(cards::CardFrame::frame_tint(&top.colors())))
                        .bg(rgb(cards::FRAME_FILL))
                }))
                .child(div().absolute().left(px(pad)).top(px(pad)).child(face_for(top)))
                .child(
                    div()
                        .absolute()
                        .bottom(px(2.0))
                        .right(px(2.0))
                        .rounded(px(4.0))
                        .bg(rgb(LIFE_BADGE_BACKGROUND))
                        .px(px(4.0))
                        .text_xs()
                        .child(format!("x{count}")),
                )
        }
    };
    div()
        .w(px(tile_width))
        .flex()
        .flex_row()
        .justify_center()
        .id(("field-slot", top_entity.to_bits()))
        .on_hover(
            move |is_hovered: &bool, window: &mut Window, cx: &mut App| {
                if let Some(report) = hover.as_ref() {
                    let next = is_hovered.then_some(top_entity);
                    report(&next, window, cx);
                }
            },
        )
        .child(tile)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::FieldSlot;
    use crate::layout;
    use crate::layout::BoardLayout;
    use crate::testing;
    use crate::testing::CardPreviewState;

    use super::field_slot;

    #[test]
    fn test_usage() {
        let forest = testing::card_snapshot_for_preview(CardPreviewState::UntappedForest);
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let shown = layout.rows(&[forest.clone(), forest]);
        let (row, slots) = shown.first().expect("a lands row");
        assert_eq!(*row, crate::layout::FieldRow::Lands);
        let slot = slots.first().expect("a group slot");
        assert!(matches!(slot, FieldSlot::Group { count: 2, .. }));
        let area = testing::player_area_for_preview(&testing::player_snapshot_for_preview(
            testing::PlayerAreaPreviewState::OpeningSeat,
        ));
        let scale = layout.tile_scale(slots.len(), 1, 1200.0, 800.0);
        field_slot(
            &area,
            slot,
            layout::PREFERRED_FIELD_TILE_WIDTH * scale,
            layout::PREFERRED_FIELD_TILE_HEIGHT * scale,
        );
    }
}
