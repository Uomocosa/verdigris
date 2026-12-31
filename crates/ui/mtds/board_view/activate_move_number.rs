use verdigris_server::MoveKind;

use crate::BoardView;

pub fn activate_move_number(view: &mut BoardView, number: u32) -> Result<(), String> {
    let Some(candidate) = view.view.moves.iter().find(|move_| move_.number == number).cloned()
    else {
        return Err("That move is no longer offered.".to_owned());
    };
    match candidate.kind {
        MoveKind::Pass | MoveKind::Concede => view.take_moves(&[number], &[]),
        MoveKind::Damage => Ok(()),
        MoveKind::Attacker | MoveKind::Blocker { .. } => {
            view.toggle_selected(number);
            Ok(())
        }
        MoveKind::Target
        | MoveKind::Mode
        | MoveKind::Number
        | MoveKind::Play
        | MoveKind::Cast
        | MoveKind::Ability
        | MoveKind::Mana => {
            let take_at_once =
                matches!(
                    candidate.kind,
                    MoveKind::Play
                        | MoveKind::Cast
                        | MoveKind::Ability
                        | MoveKind::Mana
                        | MoveKind::Number
                ) || view.view.question.as_ref().is_some_and(|question| question.maximum == 1);
            if take_at_once {
                view.take_moves(&[number], &[])
            } else {
                view.toggle_selected(number);
                Ok(())
            }
        }
    }
}

// no test_usage necessary
