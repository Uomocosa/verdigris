use crate::BoardView;
use verdigris_server::MoveKind;

pub fn confirm_selection(view: &mut BoardView) -> Result<(), String> {
    let is_damage = view.view.moves.iter().any(|candidate| candidate.kind == MoveKind::Damage);
    if is_damage {
        let chosen: Vec<(u32, u32)> = view
            .view
            .moves
            .iter()
            .filter(|candidate| candidate.kind == MoveKind::Damage)
            .map(|candidate| (candidate.number, view.damage_amount(candidate.number)))
            .filter(|(_, amount)| *amount > 0)
            .collect();
        let (moves, amounts): (Vec<u32>, Vec<u32>) = chosen.iter().copied().unzip();
        return view.take_moves(&moves, &amounts);
    }
    let moves = view.selected_moves.clone();
    view.take_moves(&moves, &[])
}

// no test_usage necessary
