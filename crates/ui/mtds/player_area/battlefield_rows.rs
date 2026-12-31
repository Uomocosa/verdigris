use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::cards;
use crate::layout;
use crate::views::{self, TAPPED_TILT_DEG};

pub fn battlefield_rows(
    area: &views::PlayerArea,
    layout: &layout::BoardLayout,
    scale_factor: f32,
) -> Vec<AnyElement> {
    let slot_box_size = |slot: &layout::FieldSlot, card_width: f32, card_height: f32| {
        let (top, count) = match slot {
            layout::FieldSlot::Single(card) => (card, 1),
            layout::FieldSlot::Group { top, count } => (top, *count),
        };
        let (base_width, base_height) = if top.is_tapped() {
            cards::TiltedImage::rotated_bounds(card_width, card_height, TAPPED_TILT_DEG)
        } else {
            (card_width, card_height)
        };
        if count <= 1 {
            (base_width, base_height)
        } else {
            let (back_width, _back_height) = layout.field_card_size(layout::FieldRow::Lands);
            let unit = card_width / back_width;
            let steps = f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(u16::MAX));
            let extra_x = if count == 2 {
                layout::LAND_PAIR_STEP_X
            } else {
                layout::LAND_PILE_STEP_X * steps
            };
            let extra_y = if count == 2 {
                0.0
            } else {
                layout::LAND_PILE_STEP_Y * steps
            };
            (
                f32::mul_add(extra_x, unit, base_width),
                f32::mul_add(extra_y, unit, base_height),
            )
        }
    };
    let shown_rows = area.shown_field_rows(layout);
    shown_rows
        .into_iter()
        .map(|(row, slots)| {
            let widths: Vec<f32> =
                slots.iter().map(|slot| layout.slot_design_width(row, slot)).collect();
            let (factor, gap, first_left) = layout.row_layout(row, area.is_opponent, &widths);
            let (row_width, row_height) = layout.field_card_size(row);
            let card_width = row_width * factor * layout.scale;
            let card_height = cards::BattlefieldCard::height_for(card_width);
            let centre_y =
                (row_height * layout.scale).mul_add(0.5, layout.row_top_y(row, area.is_opponent));
            let mut cursor = first_left;
            let mut row_elements: Vec<AnyElement> = Vec::new();
            for slot in &slots {
                let (box_width, box_height) = slot_box_size(slot, card_width, card_height);
                let centre_x = box_width.mul_add(0.5, cursor);
                let lifted = match slot {
                    layout::FieldSlot::Single(card)
                    | layout::FieldSlot::Group { top: card, .. } => card.is_lifted(),
                };
                let slot_centre_y = if lifted {
                    let direction = if area.is_opponent { 1.0 } else { -1.0 };
                    let lift_amount = match layout.orientation {
                        layout::Orientation::Landscape => layout::LANDSCAPE_ATTACKER_LIFT,
                        layout::Orientation::Portrait => layout::ATTACKER_LIFT,
                    };
                    (lift_amount * layout.scale).mul_add(direction, centre_y)
                } else {
                    centre_y
                };
                row_elements.push(
                    div()
                        .absolute()
                        .left(px(box_width.mul_add(-0.5, centre_x)))
                        .top(px(box_height.mul_add(-0.5, slot_centre_y)))
                        .child(area.field_slot(slot, card_width, card_height, scale_factor))
                        .into_any_element(),
                );
                cursor += box_width + gap;
            }
            div().absolute().inset_0().children(row_elements).into_any_element()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::layout;
    use crate::testing;

    use super::battlefield_rows;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot =
            testing::player_view_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let area = testing::player_area_for_preview(&snapshot);
        assert_eq!(battlefield_rows(&area, &layout, 1.0).len(), 0);
    }

    #[test]
    fn empty_rows_take_no_space() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot = testing::player_view_for_preview(
            testing::PlayerAreaPreviewState::DamagedSeatWithTappedCreature,
        );
        let area = testing::player_area_for_preview(&snapshot);
        assert_eq!(battlefield_rows(&area, &layout, 1.0).len(), 1);
    }

    #[test]
    fn opponent_rows_mirror_without_dropping() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot = testing::player_view_for_preview(
            testing::PlayerAreaPreviewState::DamagedSeatWithTappedCreature,
        );
        let area = testing::player_area_for_preview(&snapshot);
        let mut opponent = testing::player_area_for_preview(&snapshot);
        opponent.is_opponent = true;
        assert_eq!(battlefield_rows(&area, &layout, 1.0).len(), 1);
        assert_eq!(battlefield_rows(&opponent, &layout, 1.0).len(), 1);
    }
}
