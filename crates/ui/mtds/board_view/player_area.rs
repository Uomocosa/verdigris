use crate::BoardLayout;
use crate::LifeMotion;
use crate::views;
use crate::{PlayerView, View};

pub fn player_area(
    board: &View,
    player: &PlayerView,
    on_card_click: views::CardClickResolver,
    on_hover: views::HoverResolver,
    layout: &BoardLayout,
    is_opponent: bool,
    hidden: Vec<u64>,
    life_motion: Option<LifeMotion>,
    life_elapsed_ms: u32,
    pulse_elapsed_ms: u32,
) -> views::PlayerArea {
    views::PlayerArea {
        player: player.seat,
        life: player.life,
        library_count: player.library.len(),
        graveyard_count: player.graveyard.len(),
        exile_count: player.exile.len(),
        graveyard_top: player.graveyard.last().cloned(),
        battlefield: player.battlefield.clone(),
        hand: player.hand.clone(),
        is_opponent,
        has_priority: board.priority_seat == Some(player.seat),
        hidden,
        life_motion,
        life_elapsed_ms,
        pulse_elapsed_ms,
        on_card_click: Some(on_card_click),
        on_hover: Some(on_hover),
        on_press: None,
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
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let player = view.view.players.first().expect("two players");
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let no_click: views::CardClickResolver = Rc::new(|_, _, _| {});
        let no_hover: views::HoverResolver = Rc::new(|_, _, _| {});
        let area = player_area(
            &view.view,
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

        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let no_click: views::CardClickResolver = Rc::new(|_, _, _| {});
        let no_hover: views::HoverResolver = Rc::new(|_, _, _| {});
        let mut board = view.view;
        board.priority_seat = None;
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
        board.priority_seat = Some(board.players[0].seat);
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
        board.priority_seat = Some(board.players[1].seat);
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
