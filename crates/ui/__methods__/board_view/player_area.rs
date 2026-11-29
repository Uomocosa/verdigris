use crate::views;
use crate::{BoardSnapshot, BoardView, PlayerSnapshot};

pub fn player_area(board: &BoardSnapshot, player: &PlayerSnapshot) -> views::PlayerArea {
    views::PlayerArea {
        label: BoardView::label_for(board, player.id),
        life: player.life,
        library_count: player.library.len(),
        graveyard_count: player.graveyard.len(),
        battlefield: player.battlefield.clone(),
        hand: player.hand.clone(),
    }
}

#[cfg(test)]
mod tests {
    use crate::{BoardView, EngineHost};

    use super::player_area;

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        let player = view.snapshot.players.first().expect("two players");
        let area = player_area(&view.snapshot, player);
        assert_eq!(area.label, "Player 1");
        assert_eq!(area.hand.len(), 7);
    }
}
