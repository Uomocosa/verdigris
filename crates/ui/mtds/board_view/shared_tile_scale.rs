use crate::BoardLayout;
use crate::views;

pub fn shared_tile_scale(
    opponent: &views::PlayerArea,
    mine: &views::PlayerArea,
    layout: &BoardLayout,
    available_width: f32,
    viewport_height: f32,
) -> f32 {
    let (opponent_widest, opponent_rows) = opponent.field_grid_extent(layout);
    let (mine_widest, mine_rows) = mine.field_grid_extent(layout);
    let opponent_scale = layout.tile_scale(
        opponent_widest,
        opponent_rows,
        available_width,
        opponent.rows_available_height(layout, viewport_height),
    );
    let mine_scale = layout.tile_scale(
        mine_widest,
        mine_rows,
        available_width,
        mine.rows_available_height(layout, viewport_height),
    );
    opponent_scale.min(mine_scale)
}

#[cfg(test)]
mod tests {
    use crate::layout;
    use crate::testing;
    use crate::{BoardLayout, BoardView, EngineHost};

    use super::shared_tile_scale;

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot =
            testing::player_snapshot_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let opponent = testing::player_area_for_preview(&snapshot);
        let mine = testing::player_area_for_preview(&snapshot);
        assert_eq!(
            shared_tile_scale(&opponent, &mine, &layout, 1216.0, 800.0),
            layout.tile_scale(0, 0, 1216.0, 800.0)
        );
        assert_eq!(view.snapshot.turn_number, 1);
    }

    #[test]
    fn empty_halves_share_the_unconstrained_scale() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot =
            testing::player_snapshot_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let mut opponent = testing::player_area_for_preview(&snapshot);
        opponent.is_opponent = true;
        let mine = testing::player_area_for_preview(&snapshot);
        assert_eq!(
            shared_tile_scale(&opponent, &mine, &layout, 1216.0, 800.0),
            layout::LANDSCAPE_MAX_TILE_SCALE
        );
    }

    #[test]
    fn single_permanent_uses_the_max_scale_when_the_other_half_is_empty() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let empty =
            testing::player_snapshot_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let occupied = testing::player_snapshot_for_preview(
            testing::PlayerAreaPreviewState::DamagedSeatWithTappedCreature,
        );
        let opponent = testing::player_area_for_preview(&empty);
        let mine = testing::player_area_for_preview(&occupied);
        assert_eq!(mine.battlefield.len(), 1);
        assert_eq!(
            shared_tile_scale(&opponent, &mine, &layout, 1216.0, 800.0),
            layout::LANDSCAPE_MAX_TILE_SCALE
        );
    }
}
