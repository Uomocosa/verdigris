use std::rc::Rc;

use bevy::prelude::Entity;
use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled, Window, div, px, rgb,
};
use verdigris_rule_engine::BATTLEFIELD;

use crate::cards;
use crate::views::{
    CARD_BORDER, CardClickTarget, ClickHandler, CountStack, FIELD_BORDER, FIELD_TILE_HEIGHT,
    FIELD_TILE_RADIUS, PlayerArea,
};
use crate::{CardSnapshot, CardVisibility, FieldSlot};

pub fn field_slot(
    area: &PlayerArea,
    slot: &FieldSlot,
    tile_width: f32,
    tile_height: f32,
    scale_factor: f32,
) -> AnyElement {
    let click_for = |card: &CardSnapshot| {
        let resolver = area.on_card_click.as_ref()?;
        let target = CardClickTarget {
            card: card.clone(),
            player: area.player,
            zone: *BATTLEFIELD,
        };
        let resolver = Rc::clone(resolver);
        let handler: ClickHandler =
            Rc::new(move |_: &ClickEvent, window: &mut Window, app: &mut App| {
                resolver(&target, window, app);
            });
        Some(handler)
    };
    let face_for = |card: &CardSnapshot, clickable: bool| {
        if card.visibility == CardVisibility::Back {
            let radius = FIELD_TILE_RADIUS * tile_height / FIELD_TILE_HEIGHT;
            div()
                .w(px(tile_width))
                .h(px(tile_height))
                .rounded(px(radius))
                .overflow_hidden()
                .border(px(FIELD_BORDER))
                .border_color(rgb(CARD_BORDER))
                .child(CountStack::back_layer(
                    radius,
                    tile_width,
                    tile_height,
                    scale_factor,
                ))
                .into_any_element()
        } else {
            cards::BattlefieldCard {
                card: card.clone(),
                width: tile_width,
                height: tile_height,
                on_click: clickable.then(|| click_for(card)).flatten(),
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
            div().child(face_for(card, true)).into_any_element()
        }
        FieldSlot::Group { top, count } => {
            let mut faces = vec![face_for(top, true)];
            for index in 1..*count {
                let mut behind = top.clone();
                behind.entity = Entity::from_bits(
                    top.entity.to_bits().wrapping_add(
                        0x9e37_79b9_7f4a_7c15_u64
                            .wrapping_mul(u64::try_from(index).unwrap_or(u64::MAX)),
                    ),
                );
                faces.push(face_for(&behind, false));
            }
            PlayerArea::field_group_tile(area, top, *count, tile_width, tile_height, faces)
        }
    };
    let tile = if area.hidden.contains(&top_entity) {
        div().opacity(0.0).child(tile).into_any_element()
    } else {
        tile
    };
    div()
        .relative()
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
        field_slot(
            &area,
            slot,
            layout::FIELD_CARD_WIDTH * layout.scale,
            layout::FIELD_CARD_HEIGHT * layout.scale,
            1.0,
        );
    }
}
