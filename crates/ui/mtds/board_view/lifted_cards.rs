use verdigris_server::MoveKind;

use crate::View;

pub fn lifted_cards(board: &View, selected_moves: &[u32]) -> Vec<u64> {
    let mut lifted: Vec<u64> = Vec::new();
    for player in &board.players {
        for card in &player.battlefield {
            if card.attacking_seat.is_some() || card.blocking_id.is_some() {
                lifted.push(card.id);
            }
        }
    }
    for candidate in &board.moves {
        if selected_moves.contains(&candidate.number)
            && matches!(
                candidate.kind,
                MoveKind::Attacker | MoveKind::Blocker { .. }
            )
            && let Some(card) = candidate.card
        {
            lifted.push(card);
        }
    }
    lifted
}

// no test_usage necessary
