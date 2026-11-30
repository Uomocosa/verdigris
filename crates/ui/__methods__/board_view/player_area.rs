use crate::views;
use crate::{BoardSnapshot, BoardView, PlayerSnapshot};

pub fn player_area(
    board: &BoardSnapshot,
    player: &PlayerSnapshot,
    on_card_click: views::CardClickResolver,
    is_opponent: bool,
) -> views::PlayerArea {
    views::PlayerArea {
        player: player.id,
        label: BoardView::label_for(board, player.id),
        life: player.life,
        library_count: player.library.len(),
        graveyard_count: player.graveyard.len(),
        graveyard_top: player.graveyard.last().cloned(),
        battlefield: player.battlefield.clone(),
        hand: player.hand.clone(),
        is_opponent,
        on_card_click: Some(on_card_click),
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use crate::views;
    use crate::{BoardView, EngineHost};

    use super::player_area;

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        let player = view.snapshot.players.first().expect("two players");
        let no_click: views::CardClickResolver = Rc::new(|_, _, _| {});
        let area = player_area(&view.snapshot, player, no_click, false);
        assert_eq!(area.label, "Player 1");
        assert_eq!(area.hand.len(), 7);
        assert!(!area.is_opponent);
    }
}
