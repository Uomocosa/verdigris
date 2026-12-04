use std::rc::Rc;

use crate::BoardLayout;
use crate::views;
use crate::{BoardSnapshot, BoardView};

pub fn scaled_areas(
    board: &BoardSnapshot,
    layout: &BoardLayout,
    available_width: f32,
    viewport_height: f32,
    on_card_click: &views::CardClickResolver,
    on_hover: &views::HoverResolver,
) -> (views::PlayerArea, views::PlayerArea) {
    let mut opponent = BoardView::player_area(
        board,
        &board.players[1],
        Rc::clone(on_card_click),
        Rc::clone(on_hover),
        1.0,
        true,
    );
    let mut active = BoardView::player_area(
        board,
        &board.players[0],
        Rc::clone(on_card_click),
        Rc::clone(on_hover),
        1.0,
        false,
    );
    let scale =
        BoardView::shared_tile_scale(&opponent, &active, layout, available_width, viewport_height);
    opponent.tile_scale = scale;
    active.tile_scale = scale;
    (opponent, active)
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use crate::views;
    use crate::{BoardLayout, BoardView, EngineHost};

    use super::scaled_areas;

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let no_click: views::CardClickResolver = Rc::new(|_, _, _| {});
        let no_hover: views::HoverResolver = Rc::new(|_, _, _| {});
        let (opponent, mine) =
            scaled_areas(&view.snapshot, &layout, 1216.0, 800.0, &no_click, &no_hover);
        assert!(opponent.is_opponent);
        assert!(!mine.is_opponent);
        assert_eq!(opponent.tile_scale, mine.tile_scale);
    }
}
