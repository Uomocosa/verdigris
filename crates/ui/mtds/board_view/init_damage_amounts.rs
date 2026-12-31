use verdigris_server::MoveKind;

use crate::BoardView;

pub fn init_damage_amounts(view: &mut BoardView) {
    let layout = view.motion_layout.clone();
    let items = BoardView::battlefield_items(&view.view, &layout, &view.selected_moves);
    let receiver_x = |candidate: &verdigris_server::NumberedMove| {
        BoardView::damage_receiver_rect(&view.view, &layout, candidate, &items)
            .map_or(f32::MAX, |rect| rect.x)
    };
    let mut leftmost: Vec<(u64, Option<u64>, Option<u32>, f32)> = Vec::new();
    for candidate in &view.view.moves {
        if candidate.kind != MoveKind::Damage {
            continue;
        }
        let source = candidate.damage_source.unwrap_or(0);
        let x = receiver_x(candidate);
        match leftmost.iter_mut().find(|(entry, _, _, _)| *entry == source) {
            Some((_, card, player, entry_x)) if x < *entry_x => {
                *card = candidate.damage_receiver_card;
                *player = candidate.damage_receiver_player;
                *entry_x = x;
            }
            Some(_) => {}
            None => leftmost.push((
                source,
                candidate.damage_receiver_card,
                candidate.damage_receiver_player,
                x,
            )),
        }
    }
    let mut assigned: Vec<u64> = Vec::new();
    for candidate in &view.view.moves {
        if candidate.kind != MoveKind::Damage {
            continue;
        }
        if view.damage_amounts.iter().any(|(number, _)| *number == candidate.number) {
            continue;
        }
        let source = candidate.damage_source.unwrap_or(0);
        let is_leftmost = leftmost.iter().any(|(entry, card, player, _)| {
            *entry == source
                && *card == candidate.damage_receiver_card
                && *player == candidate.damage_receiver_player
        });
        if is_leftmost && !assigned.contains(&source) {
            assigned.push(source);
            view.damage_amounts.push((candidate.number, candidate.damage_total.unwrap_or(0)));
        } else {
            view.damage_amounts.push((candidate.number, 0));
        }
    }
}

// no test_usage necessary
