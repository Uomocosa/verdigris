use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::layout;
use crate::views;

pub fn battlefield_rows(area: &views::PlayerArea, layout: &layout::BoardLayout) -> Vec<AnyElement> {
    let scale = area.tile_scale;
    let tile_width = views::FIELD_TILE_WIDTH * scale;
    let tile_height = views::FIELD_TILE_HEIGHT * scale;
    area.shown_field_rows(layout)
        .into_iter()
        .map(|shown| {
            let row = div().flex().flex_row().justify_center().gap_2().children(
                shown.into_iter().map(|slot| area.field_slot(&slot, tile_width, tile_height)),
            );
            if area.is_opponent {
                row.mb(px(layout::BATTLEFIELD_SEAM_GAP)).into_any_element()
            } else {
                row.mt(px(layout::BATTLEFIELD_SEAM_GAP)).into_any_element()
            }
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
            testing::player_snapshot_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let area = testing::player_area_for_preview(&snapshot);
        assert_eq!(battlefield_rows(&area, &layout).len(), 0);
    }

    #[test]
    fn empty_rows_take_no_space() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot = testing::player_snapshot_for_preview(
            testing::PlayerAreaPreviewState::DamagedSeatWithTappedCreature,
        );
        let area = testing::player_area_for_preview(&snapshot);
        assert_eq!(battlefield_rows(&area, &layout).len(), 1);
    }

    #[test]
    fn opponent_rows_mirror_without_dropping() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot = testing::player_snapshot_for_preview(
            testing::PlayerAreaPreviewState::DamagedSeatWithTappedCreature,
        );
        let area = testing::player_area_for_preview(&snapshot);
        let mut opponent = testing::player_area_for_preview(&snapshot);
        opponent.is_opponent = true;
        assert_eq!(battlefield_rows(&area, &layout).len(), 1);
        assert_eq!(battlefield_rows(&opponent, &layout).len(), 1);
    }
}
