use verdigris_server::MoveKind;

use crate::layout;
use crate::views::{ClickPlace, Clickable};
use crate::{BoardLayout, BoardView, View};

pub fn damage_items(board: &View, layout: &BoardLayout, items: &[Clickable]) -> Vec<Clickable> {
    let mut lines: Vec<Clickable> = Vec::new();
    for candidate in board.moves.iter().filter(|candidate| candidate.kind == MoveKind::Damage) {
        let Some(receiver_rect) = BoardView::damage_receiver_rect(board, layout, candidate, items)
        else {
            continue;
        };
        let receiver_name = BoardView::damage_receiver_name(board, candidate);
        let stepper = BoardView::damage_stepper_rect(
            layout,
            receiver_rect,
            candidate.damage_receiver_player.is_some(),
        );
        let button_w = layout::DAMAGE_STEPPER_HEIGHT * layout.scale;
        lines.push(Clickable {
            name: format!("{receiver_name} minus"),
            place: ClickPlace::Button,
            card: candidate.damage_receiver_card,
            rect: layout::Rect {
                x: stepper.x,
                y: stepper.y,
                width: button_w,
                height: stepper.height,
            },
            move_number: Some(candidate.number),
        });
        lines.push(Clickable {
            name: format!("{receiver_name} plus"),
            place: ClickPlace::Button,
            card: candidate.damage_receiver_card,
            rect: layout::Rect {
                x: stepper.x + stepper.width - button_w,
                y: stepper.y,
                width: button_w,
                height: stepper.height,
            },
            move_number: Some(candidate.number),
        });
    }
    lines
}

// no test_usage necessary
