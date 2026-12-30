use std::rc::Rc;

use bevy::prelude::Entity;

use crate::BoardLayout;
use crate::LifeMotion;
use crate::views;
use crate::{BoardSnapshot, BoardView};

pub fn scaled_areas(
    board: &BoardSnapshot,
    layout: &BoardLayout,
    on_card_click: &views::CardClickResolver,
    on_hover: &views::HoverResolver,
    hidden: &[Vec<Entity>],
    life: &[Option<LifeMotion>],
    life_elapsed_ms: u32,
    pulse_elapsed_ms: u32,
) -> (views::PlayerArea, views::PlayerArea) {
    let take = |seat: usize, values: &[Vec<Entity>]| values.get(seat).cloned().unwrap_or_default();
    let opponent = BoardView::player_area(
        board,
        &board.players[1],
        Rc::clone(on_card_click),
        Rc::clone(on_hover),
        layout,
        true,
        take(1, hidden),
        life.get(1).copied().flatten(),
        life_elapsed_ms,
        pulse_elapsed_ms,
    );
    let active = BoardView::player_area(
        board,
        &board.players[0],
        Rc::clone(on_card_click),
        Rc::clone(on_hover),
        layout,
        false,
        take(0, hidden),
        life.first().copied().flatten(),
        life_elapsed_ms,
        pulse_elapsed_ms,
    );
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
        let (opponent, mine) = scaled_areas(
            &view.snapshot,
            &layout,
            &no_click,
            &no_hover,
            &[],
            &[],
            0,
            0,
        );
        assert!(opponent.is_opponent);
        assert!(!mine.is_opponent);
        assert_eq!(opponent.layout, mine.layout);
    }
}
