use verdigris_rule_engine::turns;

use crate::BoardView;

pub fn refresh_from_source(view: &mut BoardView) {
    if view.is_online() {
        view.sync_from_online();
        return;
    }
    if view.drive_seat_one {
        for _ in 0..40 {
            let own_view = view.game.view(0);
            if own_view.priority_seat == Some(1) {
                let seat_view = view.game.view(1);
                if seat_view.is_game_over || seat_view.question.is_some() {
                    break;
                }
                let pass: Vec<u32> = seat_view
                    .moves
                    .iter()
                    .filter(|candidate| candidate.kind == verdigris_server::MoveKind::Pass)
                    .map(|candidate| candidate.number)
                    .collect();
                if pass.is_empty() || view.game.take(1, seat_view.revision, &pass, &[]).is_err() {
                    break;
                }
                continue;
            }
            let declare_step = matches!(
                own_view.step,
                turns::Step::DeclareAttackers | turns::Step::DeclareBlockers
            );
            let has_declaration = own_view.moves.iter().any(|candidate| {
                matches!(
                    candidate.kind,
                    verdigris_server::MoveKind::Attacker
                        | verdigris_server::MoveKind::Blocker { .. }
                )
            });
            if !declare_step || own_view.priority_seat != Some(0) || has_declaration {
                break;
            }
            let pass: Vec<u32> = own_view
                .moves
                .iter()
                .filter(|candidate| candidate.kind == verdigris_server::MoveKind::Pass)
                .map(|candidate| candidate.number)
                .collect();
            if pass.is_empty() || view.game.take(0, own_view.revision, &pass, &[]).is_err() {
                break;
            }
        }
    }
    let next = view.game.view(0);
    if next.revision != view.view.revision {
        view.selected_moves.clear();
        view.pending_blocker = None;
        view.card_menu = None;
        view.concede_until_us = None;
        view.damage_amounts.clear();
    }
    view.advance_motion(&next);
    view.view = next;
    view.init_damage_amounts();
}

// no test_usage necessary
