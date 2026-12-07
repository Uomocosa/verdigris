use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::CardSnapshot;
use crate::CardVisibility;
use crate::cards;
use crate::views::{FIELD_TILE_WIDTH, HandFan, LIFE_BADGE_BACKGROUND, PlayerArea, TAPPED_TILT_DEG};

const GROUP_OFFSET: f32 = 5.0;

pub fn field_group_tile(
    _area: &PlayerArea,
    top: &CardSnapshot,
    count: usize,
    tile_width: f32,
    tile_height: f32,
    face: AnyElement,
) -> AnyElement {
    debug_assert_ne!(top.visibility, CardVisibility::Hidden);
    let is_tapped = top.is_tapped();
    let underlayers = if is_tapped {
        0
    } else {
        count.saturating_sub(1).min(2)
    };
    let pad = GROUP_OFFSET * tile_width / FIELD_TILE_WIDTH;
    let face_offset = if is_tapped { 0.0 } else { pad };
    let box_width = if is_tapped {
        let (rotated_width, _) =
            cards::TiltedImage::rotated_bounds(tile_width, tile_height, TAPPED_TILT_DEG);
        rotated_width
    } else {
        tile_width + pad
    };
    let box_height = if is_tapped {
        tile_height
    } else {
        tile_height + pad
    };
    div()
        .relative()
        .w(px(box_width))
        .h(px(box_height))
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
        .child(div().absolute().left(px(face_offset)).top(px(face_offset)).child(face))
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
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::{IntoElement as _, div};

    use crate::testing;
    use crate::testing::CardPreviewState;
    use crate::views::{FIELD_TILE_HEIGHT, FIELD_TILE_WIDTH};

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
            FIELD_TILE_WIDTH,
            FIELD_TILE_HEIGHT,
            div().into_any_element(),
        );
        assert_eq!(top.name(), "Forest");
    }
}
