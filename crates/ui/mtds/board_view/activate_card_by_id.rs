use verdigris_server::MoveKind;

use crate::BoardView;

pub fn activate_card_by_id(view: &mut BoardView, card: u64) -> Result<(), String> {
    if view.card_menu.is_some() && view.card_menu != Some(card) {
        view.card_menu = None;
    }
    let blocker_moves: Vec<verdigris_server::NumberedMove> = view
        .view
        .moves
        .iter()
        .filter(|candidate| matches!(candidate.kind, MoveKind::Blocker { .. }))
        .cloned()
        .collect();
    if !blocker_moves.is_empty() {
        view.activate_blocker_click(card, &blocker_moves);
        return Ok(());
    }
    let attacker_moves: Vec<u32> = view
        .view
        .moves
        .iter()
        .filter(|candidate| candidate.kind == MoveKind::Attacker && candidate.card == Some(card))
        .map(|candidate| candidate.number)
        .collect();
    if !attacker_moves.is_empty() {
        let has_other_moves = view.view.moves.iter().any(|candidate| {
            candidate.card == Some(card)
                && matches!(
                    candidate.kind,
                    MoveKind::Play | MoveKind::Cast | MoveKind::Ability | MoveKind::Mana
                )
        });
        if has_other_moves {
            view.card_menu = if view.card_menu == Some(card) {
                None
            } else {
                Some(card)
            };
        } else if let Some(number) = attacker_moves.first().copied() {
            view.toggle_selected(number);
        }
        return Ok(());
    }
    if view.view.question.is_some() {
        let targets: Vec<u32> = view
            .view
            .moves
            .iter()
            .filter(|candidate| candidate.kind == MoveKind::Target && candidate.card == Some(card))
            .map(|candidate| candidate.number)
            .collect();
        if !targets.is_empty() {
            return targets
                .first()
                .copied()
                .map_or(Ok(()), |number| view.activate_move_number(number));
        }
        return Ok(());
    }
    let own_moves: Vec<u32> = view
        .view
        .moves
        .iter()
        .filter(|candidate| {
            candidate.card == Some(card)
                && matches!(
                    candidate.kind,
                    MoveKind::Play | MoveKind::Cast | MoveKind::Ability | MoveKind::Mana
                )
        })
        .map(|candidate| candidate.number)
        .collect();
    match own_moves.len() {
        0 => Ok(()),
        1 => view.take_moves(&own_moves, &[]),
        _ => {
            view.card_menu = if view.card_menu == Some(card) {
                None
            } else {
                Some(card)
            };
            Ok(())
        }
    }
}

// no test_usage necessary
