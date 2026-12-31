use gpui::Context;

use crate::BoardView;
use verdigris_server::MoveKind;

pub fn confirm_primary(view: &mut BoardView, cx: &mut Context<BoardView>) {
    let has_attackers_or_blockers = view.view.moves.iter().any(|candidate| {
        matches!(
            candidate.kind,
            MoveKind::Attacker | MoveKind::Blocker { .. }
        )
    });
    let damage_open = view.view.moves.iter().any(|candidate| candidate.kind == MoveKind::Damage);
    let question_allows_empty =
        view.view.question.as_ref().is_some_and(|question| question.minimum == 0);
    if damage_open
        || !view.selected_moves.is_empty()
        || has_attackers_or_blockers
        || question_allows_empty
    {
        if let Err(text) = view.confirm_selection() {
            view.toast = Some(text);
        }
    } else {
        view.pass_priority(cx);
        return;
    }
    cx.notify();
}

// no test_usage necessary
