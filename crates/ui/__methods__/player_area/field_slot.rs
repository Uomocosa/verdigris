use std::rc::Rc;

use gpui::{AnyElement, App, ClickEvent, IntoElement, ParentElement, Styled, Window, div, px, rgb};
use verdigris_rule_engine::BATTLEFIELD;

use crate::views::{
    CARD_BORDER, CREATURE_TINT, CardClickTarget, CardFace, CardView, ClickHandler, FIELD_BORDER,
    FIELD_TILE_HEIGHT, FIELD_TILE_RADIUS, FIELD_TILE_WIDTH, HandFan, LAND_TINT,
    LIFE_BADGE_BACKGROUND, PlayerArea,
};
use crate::{CardSnapshot, CardVisibility, FieldSlot};

const GROUP_OFFSET: f32 = 5.0;

pub fn field_slot(area: &PlayerArea, slot: &FieldSlot, tile_width: f32) -> AnyElement {
    let click_for = |card: &CardSnapshot| {
        area.on_card_click.as_ref().map(|resolver| {
            let resolver = Rc::clone(resolver);
            let target = CardClickTarget {
                card: card.clone(),
                player: area.player,
                zone: BATTLEFIELD,
            };
            let handler: ClickHandler = Box::new(
                move |_event: &ClickEvent, window: &mut Window, app: &mut App| {
                    resolver(&target, window, app);
                },
            );
            handler
        })
    };
    let face_for = |card: &CardSnapshot| {
        if card.visibility == CardVisibility::Back {
            CardFace::Back
        } else {
            CardFace::Field
        }
    };
    let tile = match slot {
        FieldSlot::Single(card) => {
            debug_assert_ne!(card.visibility, CardVisibility::Hidden);
            div().child(CardView {
                card: card.clone(),
                face: face_for(card),
                on_click: click_for(card),
            })
        }
        FieldSlot::Group { top, count } => {
            debug_assert_ne!(top.visibility, CardVisibility::Hidden);
            let underlayers = count.saturating_sub(1).min(2);
            let pad = GROUP_OFFSET * HandFan::scalar_count(underlayers);
            div()
                .relative()
                .w(px(FIELD_TILE_WIDTH + pad))
                .h(px(FIELD_TILE_HEIGHT + pad))
                .children((0..underlayers).map(|index| {
                    let shift = GROUP_OFFSET * HandFan::scalar_count(index);
                    div()
                        .absolute()
                        .left(px(shift))
                        .top(px(shift))
                        .w(px(FIELD_TILE_WIDTH))
                        .h(px(FIELD_TILE_HEIGHT))
                        .rounded(px(FIELD_TILE_RADIUS))
                        .border(px(FIELD_BORDER))
                        .border_color(rgb(CARD_BORDER))
                        .bg(rgb(if top.is_land {
                            LAND_TINT
                        } else {
                            CREATURE_TINT
                        }))
                }))
                .child(div().absolute().left(px(pad)).top(px(pad)).child(CardView {
                    card: top.clone(),
                    face: face_for(top),
                    on_click: click_for(top),
                }))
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
    div().w(px(tile_width)).flex().flex_row().justify_center().child(tile).into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::FieldSlot;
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
        field_slot(&area, slot, layout.fit_tile_width(slots.len(), 1200.0));
    }
}
