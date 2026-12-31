use crate::BoardView;
use verdigris_server::MoveKind;

pub fn damage_adjust(view: &mut BoardView, number: u32, delta: i32) {
    let Some(candidate) = view.view.moves.iter().find(|move_| move_.number == number).cloned()
    else {
        return;
    };
    let source = candidate.damage_source.unwrap_or(0);
    let total = candidate.damage_total.unwrap_or(0);
    let current = view.damage_amount(number);
    let others: u32 = view
        .view
        .moves
        .iter()
        .filter(|move_| {
            move_.kind == MoveKind::Damage
                && move_.damage_source.unwrap_or(0) == source
                && move_.number != number
        })
        .map(|move_| view.damage_amount(move_.number))
        .sum();
    let room = total.saturating_sub(others);
    let next = if delta < 0 {
        current.saturating_sub(delta.unsigned_abs())
    } else {
        current.saturating_add(u32::try_from(delta).unwrap_or(u32::MAX)).min(room)
    };
    if let Some((_, slot_amount)) = view.damage_amounts.iter_mut().find(|(seen, _)| *seen == number)
    {
        *slot_amount = next;
    } else {
        view.damage_amounts.push((number, next));
    }
}

// no test_usage necessary
