use std::rc::Rc;

use crate::BoardLayout;
use crate::LifeMotion;
use crate::views;
use crate::{BoardView, PlayerView, View};
use verdigris_server::ManaPoolView;

pub fn scaled_areas(
    board: &View,
    layout: &BoardLayout,
    on_card_click: &views::CardClickResolver,
    on_hover: &views::HoverResolver,
    on_press: &views::PressResolver,
    hidden: &[Vec<u64>],
    life: &[Option<LifeMotion>],
    life_elapsed_ms: u32,
    pulse_elapsed_ms: u32,
) -> (views::PlayerArea, views::PlayerArea) {
    let take = |seat: usize, values: &[Vec<u64>]| values.get(seat).cloned().unwrap_or_default();
    let empty_seat_one = PlayerView {
        seat: 1,
        life: 0,
        mana_pool: ManaPoolView {
            white: 0,
            blue: 0,
            black: 0,
            red: 0,
            green: 0,
            colorless: 0,
        },
        hand: Vec::new(),
        library: Vec::new(),
        graveyard: Vec::new(),
        exile: Vec::new(),
        command_zone: Vec::new(),
        battlefield: Vec::new(),
    };
    let empty_seat_zero = PlayerView {
        seat: 0,
        ..empty_seat_one.clone()
    };
    let (seat_zero, seat_one) = match board.players.as_slice() {
        [zero, one, ..] => (zero, one),
        [zero] => (zero, &empty_seat_one),
        _ => (&empty_seat_zero, &empty_seat_one),
    };
    let mut opponent = BoardView::player_area(
        board,
        seat_one,
        Rc::clone(on_card_click),
        Rc::clone(on_hover),
        layout,
        true,
        take(1, hidden),
        life.get(1).copied().flatten(),
        life_elapsed_ms,
        pulse_elapsed_ms,
    );
    let mut active = BoardView::player_area(
        board,
        seat_zero,
        Rc::clone(on_card_click),
        Rc::clone(on_hover),
        layout,
        false,
        take(0, hidden),
        life.first().copied().flatten(),
        life_elapsed_ms,
        pulse_elapsed_ms,
    );
    opponent.on_press = Some(Rc::clone(on_press));
    active.on_press = Some(Rc::clone(on_press));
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
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let no_click: views::CardClickResolver = Rc::new(|_, _, _| {});
        let no_hover: views::HoverResolver = Rc::new(|_, _, _| {});
        let no_press: views::PressResolver = Rc::new(|_, _, _| {});
        let (opponent, mine) = scaled_areas(
            &view.view,
            &layout,
            &no_click,
            &no_hover,
            &no_press,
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
