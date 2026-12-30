use bevy::prelude::Entity;

use crate::BoardLayout;
use crate::LifeMotion;
use crate::views;
use crate::{BoardSnapshot, PlayerSnapshot};

pub fn player_area(
    board: &BoardSnapshot,
    player: &PlayerSnapshot,
    on_card_click: views::CardClickResolver,
    on_hover: views::HoverResolver,
    layout: &BoardLayout,
    is_opponent: bool,
    hidden: Vec<Entity>,
    life_motion: Option<LifeMotion>,
    life_elapsed_ms: u32,
    pulse_elapsed_ms: u32,
) -> views::PlayerArea {
    views::PlayerArea {
        player: player.id,
        life: player.life,
        library_count: player.library.len(),
        graveyard_count: player.graveyard.len(),
        graveyard_top: player.graveyard.last().cloned(),
        battlefield: player.battlefield.clone(),
        hand: player.hand.clone(),
        is_opponent,
        has_priority: board.priority_player == Some(player.id),
        hidden,
        life_motion,
        life_elapsed_ms,
        pulse_elapsed_ms,
        on_card_click: Some(on_card_click),
        on_hover: Some(on_hover),
        layout: layout.clone(),
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use crate::BoardLayout;
    use crate::views;
    use crate::{BoardView, EngineHost};

    use super::player_area;

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        let player = view.snapshot.players.first().expect("two players");
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let no_click: views::CardClickResolver = Rc::new(|_, _, _| {});
        let no_hover: views::HoverResolver = Rc::new(|_, _, _| {});
        let area = player_area(
            &view.snapshot,
            player,
            no_click,
            no_hover,
            &layout,
            false,
            Vec::new(),
            None,
            0,
            0,
        );
        assert_eq!(area.hand.len(), 7);
        assert!(!area.is_opponent);
    }

    #[test]
    fn only_the_player_with_priority_has_it() {
        use std::rc::Rc;

        use crate::views;
        use crate::{BoardLayout, BoardView, EngineHost};

        use super::player_area;

        let view = BoardView::from(EngineHost::new_two_player());
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let no_click: views::CardClickResolver = Rc::new(|_, _, _| {});
        let no_hover: views::HoverResolver = Rc::new(|_, _, _| {});
        let mut board = view.snapshot;
        board.priority_player = None;
        for (seat, expected) in [(0, false), (1, false)] {
            let player = &board.players[seat];
            let area = player_area(
                &board,
                player,
                Rc::clone(&no_click),
                Rc::clone(&no_hover),
                &layout,
                seat == 1,
                Vec::new(),
                None,
                0,
                0,
            );
            assert_eq!(area.has_priority, expected, "nobody has priority");
        }
        board.priority_player = Some(board.players[0].id);
        let mine = player_area(
            &board,
            &board.players[0],
            Rc::clone(&no_click),
            Rc::clone(&no_hover),
            &layout,
            false,
            Vec::new(),
            None,
            0,
            0,
        );
        assert!(mine.has_priority);
        board.priority_player = Some(board.players[1].id);
        let opponent = player_area(
            &board,
            &board.players[1],
            no_click,
            no_hover,
            &layout,
            true,
            Vec::new(),
            None,
            0,
            0,
        );
        assert!(opponent.has_priority);
        let mine = player_area(
            &board,
            &board.players[0],
            Rc::new(|_, _, _| {}),
            Rc::new(|_, _, _| {}),
            &layout,
            false,
            Vec::new(),
            None,
            0,
            0,
        );
        assert!(!mine.has_priority);
    }
}
