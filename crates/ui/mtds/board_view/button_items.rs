use verdigris_server::MoveKind;

use crate::views::{ClickPlace, Clickable};
use crate::{BoardLayout, BoardView, View};

pub fn button_items(
    board: &View,
    layout: &BoardLayout,
    selected_moves: &[u32],
    concede_armed: bool,
    amounts: &[(u32, u32)],
) -> Vec<Clickable> {
    let mut items: Vec<Clickable> = Vec::new();
    let (label, _) = BoardView::primary_label(board, selected_moves, amounts);
    items.push(Clickable {
        name: label,
        place: ClickPlace::Button,
        card: None,
        rect: layout.main_button_rect(),
        move_number: None,
    });
    items.push(Clickable {
        name: "Pass until something happens".to_owned(),
        place: ClickPlace::Button,
        card: None,
        rect: layout.pass_button_rect(),
        move_number: board
            .moves
            .iter()
            .find(|candidate| candidate.kind == MoveKind::Pass)
            .map(|candidate| candidate.number),
    });
    if board.moves.iter().any(|candidate| candidate.kind == MoveKind::Attacker) {
        items.push(Clickable {
            name: "Attack with all".to_owned(),
            place: ClickPlace::Button,
            card: None,
            rect: layout.attack_button_rect(),
            move_number: None,
        });
    }
    items.push(Clickable {
        name: "New game".to_owned(),
        place: ClickPlace::Button,
        card: None,
        rect: layout.new_game_button_rect(),
        move_number: None,
    });
    items.push(Clickable {
        name: if concede_armed {
            "Really concede?".to_owned()
        } else {
            "Concede".to_owned()
        },
        place: ClickPlace::Button,
        card: None,
        rect: BoardView::concede_rect(layout),
        move_number: board
            .moves
            .iter()
            .find(|candidate| candidate.kind == MoveKind::Concede)
            .map(|candidate| candidate.number),
    });
    items.push(Clickable {
        name: "Info".to_owned(),
        place: ClickPlace::Button,
        card: None,
        rect: layout.info_button_rect(),
        move_number: None,
    });
    items
}

// no test_usage necessary
