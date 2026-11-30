use gpui::{AnyElement, IntoElement, ParentElement, Styled, div};

use crate::CardVisibility;
use crate::layout::{BoardLayout, FieldSlot};
use crate::views;

pub fn battlefield_rows(
    area: &views::PlayerArea,
    layout: &BoardLayout,
    available_width: f32,
    available_height: f32,
) -> Vec<AnyElement> {
    let mut rows = layout.rows(&area.battlefield);
    if area.is_opponent {
        rows.reverse();
    }
    let shown_rows: Vec<Vec<&FieldSlot>> = rows
        .iter()
        .map(|(_, slots)| {
            slots
                .iter()
                .filter(|slot| {
                    let top = match slot {
                        FieldSlot::Single(card) | FieldSlot::Group { top: card, .. } => card,
                    };
                    top.visibility != CardVisibility::Hidden
                })
                .collect()
        })
        .filter(|shown: &Vec<&FieldSlot>| !shown.is_empty())
        .collect();
    let row_count = shown_rows.len();
    shown_rows
        .into_iter()
        .map(|shown| {
            let widest = shown.len();
            let scale = layout.tile_scale(widest, row_count, available_width, available_height);
            let tile_width = views::FIELD_TILE_WIDTH * scale;
            let tile_height = views::FIELD_TILE_HEIGHT * scale;
            div()
                .flex()
                .flex_row()
                .justify_center()
                .gap_2()
                .children(
                    shown.into_iter().map(|slot| area.field_slot(slot, tile_width, tile_height)),
                )
                .into_any_element()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::layout::BoardLayout;
    use crate::testing;

    use super::battlefield_rows;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot =
            testing::player_snapshot_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let area = testing::player_area_for_preview(&snapshot);
        let rows = battlefield_rows(&area, &layout, 1200.0, 800.0);
        assert_eq!(rows.len(), 0);
    }

    #[test]
    fn empty_rows_take_no_space() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot = testing::player_snapshot_for_preview(
            testing::PlayerAreaPreviewState::DamagedSeatWithTappedCreature,
        );
        let area = testing::player_area_for_preview(&snapshot);
        let rows = battlefield_rows(&area, &layout, 1200.0, 800.0);
        assert_eq!(rows.len(), 1);
    }

    #[test]
    fn opponent_rows_mirror_without_dropping() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot = testing::player_snapshot_for_preview(
            testing::PlayerAreaPreviewState::DamagedSeatWithTappedCreature,
        );
        let area = testing::player_area_for_preview(&snapshot);
        let mut opponent = testing::player_area_for_preview(&snapshot);
        opponent.is_opponent = true;
        assert_eq!(battlefield_rows(&area, &layout, 1200.0, 800.0).len(), 1);
        assert_eq!(battlefield_rows(&opponent, &layout, 1200.0, 800.0).len(), 1);
    }
}
