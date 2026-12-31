use crate::{CardView, ManaPoolView, PlayerSnapshot, PlayerView};

pub fn from_snapshot(seat: u32, player: &PlayerSnapshot) -> PlayerView {
    PlayerView {
        seat,
        life: player.life,
        mana_pool: ManaPoolView::from(player.mana_pool),
        hand: player.hand.iter().map(CardView::from).collect(),
        library: player.library.iter().map(CardView::from).collect(),
        graveyard: player.graveyard.iter().map(CardView::from).collect(),
        exile: player.exile.iter().map(CardView::from).collect(),
        command_zone: player.command_zone.iter().map(CardView::from).collect(),
        battlefield: player.battlefield.iter().map(CardView::from).collect(),
    }
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;

    use super::from_snapshot;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let board = host.snapshot(0);
        let view = from_snapshot(0, &board.players[0]);
        assert_eq!(view.seat, 0);
        assert_eq!(view.life, 20);
        assert_eq!(view.hand.len(), 7);
        assert_eq!(view.library.len(), 20);
    }
}
