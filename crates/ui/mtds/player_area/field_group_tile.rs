use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::CardSnapshot;
use crate::CardVisibility;
use crate::cards;
use crate::constants;
use crate::layout;
use crate::views::{BADGE_BACKGROUND, CREAM_TEXT, PlayerArea, TAPPED_TILT_DEG};

pub fn field_group_tile(
    area: &PlayerArea,
    top: &CardSnapshot,
    count: usize,
    tile_width: f32,
    tile_height: f32,
    faces: Vec<AnyElement>,
) -> AnyElement {
    debug_assert_ne!(top.visibility, CardVisibility::Hidden);
    let is_tapped = top.is_tapped();
    let (back_width, _back_height) = area.layout.field_card_size(layout::FieldRow::Lands);
    let unit = tile_width / back_width;
    let horizontal_step = if count == 2 {
        layout::LAND_PAIR_STEP_X
    } else {
        layout::LAND_PILE_STEP_X
    };
    let vertical_step = if count == 2 {
        0.0
    } else {
        layout::LAND_PILE_STEP_Y
    };
    let extra_steps = f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(u16::MAX));
    let (base_width, base_height) = if is_tapped {
        cards::TiltedImage::rotated_bounds(tile_width, tile_height, TAPPED_TILT_DEG)
    } else {
        (tile_width, tile_height)
    };
    let box_width = f32::mul_add(horizontal_step * extra_steps, unit, base_width);
    let box_height = f32::mul_add(vertical_step * extra_steps, unit, base_height);
    let front_top = vertical_step * extra_steps * unit;
    let mut elements: Vec<AnyElement> = Vec::new();
    for (index, face) in faces.into_iter().enumerate() {
        let behind = f32::from(u16::try_from(index).unwrap_or(u16::MAX));
        let left = horizontal_step * behind * unit;
        let face_top = f32::mul_add(vertical_step * behind, -unit, front_top);
        elements
            .push(div().absolute().left(px(left)).top(px(face_top)).child(face).into_any_element());
    }
    let mut tile = div().relative().w(px(box_width)).h(px(box_height)).children(elements);
    if count >= 3 {
        tile = tile.child(
            div()
                .absolute()
                .left(px(12.0_f32.mul_add(-unit, 0.0)))
                .top(px(6.0_f32.mul_add(-unit, front_top)))
                .h(px(20.0 * unit))
                .rounded(px(5.0 * unit))
                .bg(rgba(BADGE_BACKGROUND))
                .border(px(unit))
                .border_color(rgb(constants::BRASS))
                .px(px(6.0 * unit))
                .flex()
                .items_center()
                .font_family("Inter")
                .font_weight(FontWeight::BOLD)
                .text_size(px(12.0 * unit))
                .text_color(rgb(CREAM_TEXT))
                .child(format!("\u{00d7}{count}")),
        );
    }
    tile.into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::{IntoElement as _, div};

    use crate::layout;
    use crate::testing;
    use crate::testing::CardPreviewState;
    use crate::views::FIELD_TILE_HEIGHT;

    use super::field_group_tile;

    #[test]
    fn test_usage() {
        let top = testing::card_snapshot_for_preview(CardPreviewState::UntappedForest);
        let area = testing::player_area_for_preview(&testing::player_snapshot_for_preview(
            testing::PlayerAreaPreviewState::OpeningSeat,
        ));
        let _tile = field_group_tile(
            &area,
            &top,
            3,
            layout::FIELD_CARD_WIDTH,
            FIELD_TILE_HEIGHT,
            vec![
                div().into_any_element(),
                div().into_any_element(),
                div().into_any_element(),
            ],
        );
        assert_eq!(top.name(), "Forest");
    }
}
