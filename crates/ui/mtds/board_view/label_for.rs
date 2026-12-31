use crate::View;

pub fn label_for(board: &View, seat: u32) -> String {
    board.players.iter().position(|player| player.seat == seat).map_or_else(
        || "unknown".to_owned(),
        |index| format!("Player {}", index.saturating_add(1)),
    )
}

#[cfg(test)]
mod tests {
    use crate::{BoardView, EngineHost};

    use super::label_for;

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let active = view.view.active_seat;
        assert_eq!(label_for(&view.view, active), "Player 1");
        assert_eq!(label_for(&view.view, u32::MAX), "unknown");
    }
}
