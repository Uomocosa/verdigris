use crate::{BoardView, View};

pub fn win_text(board: &View, is_online: bool) -> Option<String> {
    let winner = board.winner_seat?;
    if !is_online {
        return Some(format!("{} wins", BoardView::label_for(board, winner)));
    }
    let is_viewer = board.players.first().is_some_and(|player| player.seat == winner);
    Some(if is_viewer { "You win" } else { "You lose" }.to_owned())
}

#[cfg(test)]
mod tests {
    use crate::{BoardView, EngineHost};

    use super::win_text;

    #[test]
    fn test_usage() {
        let mut view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ))
        .view;
        assert_eq!(win_text(&view, true), None);
        let mine = view.players.first().map(|player| player.seat);
        let theirs = view.players.get(1).map(|player| player.seat);
        view.winner_seat = mine;
        assert_eq!(win_text(&view, true).as_deref(), Some("You win"));
        assert_eq!(win_text(&view, false).as_deref(), Some("Player 1 wins"));
        view.winner_seat = theirs;
        assert_eq!(win_text(&view, true).as_deref(), Some("You lose"));
    }
}
