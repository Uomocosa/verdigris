use crate::BoardView;
use verdigris_server::MoveKind;

pub fn damage_left(view: &BoardView) -> u32 {
    let mut totals: Vec<(u64, u32)> = Vec::new();
    let mut assigned = 0_u32;
    for candidate in &view.view.moves {
        if candidate.kind != MoveKind::Damage {
            continue;
        }
        let source = candidate.damage_source.unwrap_or(0);
        if !totals.iter().any(|(seen, _)| *seen == source) {
            totals.push((source, candidate.damage_total.unwrap_or(0)));
        }
        assigned = assigned.saturating_add(view.damage_amount(candidate.number));
    }
    let total: u32 = totals.iter().map(|(_, amount)| *amount).sum();
    total.saturating_sub(assigned)
}

// no test_usage necessary
