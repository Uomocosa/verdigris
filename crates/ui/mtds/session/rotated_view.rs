use verdigris_server::{StackTargetView, View};

pub fn rotated_view(view: &View, seat: u32) -> View {
    if seat == 0 {
        return view.clone();
    }
    let other = |value: u32| u32::from(value == 0);
    let mut rotated = view.clone();
    rotated.players.swap(0, 1);
    for player in &mut rotated.players {
        player.seat = other(player.seat);
        for card in player
            .hand
            .iter_mut()
            .chain(player.library.iter_mut())
            .chain(player.graveyard.iter_mut())
            .chain(player.exile.iter_mut())
            .chain(player.command_zone.iter_mut())
            .chain(player.battlefield.iter_mut())
        {
            if let Some(attacking) = card.attacking_seat {
                card.attacking_seat = Some(other(attacking));
            }
        }
    }
    rotated.active_seat = other(rotated.active_seat);
    if let Some(priority) = rotated.priority_seat {
        rotated.priority_seat = Some(other(priority));
    }
    if let Some(winner) = rotated.winner_seat {
        rotated.winner_seat = Some(other(winner));
    }
    for item in &mut rotated.stack {
        item.controller_seat = other(item.controller_seat);
        for target in &mut item.targets {
            if let StackTargetView::Player(player) = target {
                *player = other(*player);
            }
        }
    }
    rotated
}

// no test_usage necessary
