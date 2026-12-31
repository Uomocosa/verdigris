use verdigris_server::MoveKind;

use crate::View;

pub fn primary_label(
    board: &View,
    selected_moves: &[u32],
    amounts: &[(u32, u32)],
) -> (String, bool) {
    if board.is_game_over {
        return ("Pass".to_owned(), false);
    }
    let any_selected =
        board.moves.iter().any(|candidate| selected_moves.contains(&candidate.number));
    if board.moves.iter().any(|candidate| candidate.kind == MoveKind::Attacker) {
        return (
            if selected_moves.is_empty() {
                "No attack".to_owned()
            } else {
                "Attack".to_owned()
            },
            true,
        );
    }
    if board.moves.iter().any(|candidate| matches!(candidate.kind, MoveKind::Blocker { .. })) {
        return (
            if selected_moves.is_empty() {
                "No block".to_owned()
            } else {
                "Block".to_owned()
            },
            true,
        );
    }
    if board.moves.iter().any(|candidate| candidate.kind == MoveKind::Damage) {
        let mut totals: Vec<(u64, u32)> = Vec::new();
        let mut assigned = 0_u32;
        for candidate in &board.moves {
            if candidate.kind != MoveKind::Damage {
                continue;
            }
            let source = candidate.damage_source.unwrap_or(0);
            if !totals.iter().any(|(seen, _)| *seen == source) {
                totals.push((source, candidate.damage_total.unwrap_or(0)));
            }
            assigned = assigned.saturating_add(
                amounts
                    .iter()
                    .find(|(number, _)| *number == candidate.number)
                    .map_or(0, |(_, amount)| *amount),
            );
        }
        let total: u32 = totals.iter().map(|(_, amount)| *amount).sum();
        return ("Done".to_owned(), total.saturating_sub(assigned) == 0);
    }
    if let Some(question) = &board.question {
        let count = u32::try_from(selected_moves.len()).unwrap_or(u32::MAX);
        let enabled = count >= question.minimum && count <= question.maximum;
        if any_selected || question.minimum == 0 {
            return ("Done".to_owned(), enabled);
        }
        return ("Pass".to_owned(), false);
    }
    if board.moves.iter().any(|candidate| candidate.kind == MoveKind::Pass) {
        ("Pass".to_owned(), true)
    } else {
        ("Pass".to_owned(), false)
    }
}

#[cfg(test)]
mod tests {
    use super::primary_label;
    use crate::{BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let (label, enabled) = primary_label(&view.view, &[], &[]);
        assert_eq!(label, "Pass");
        assert!(enabled);
    }
}
