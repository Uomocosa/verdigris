use atomic_delegate_macros::atomic_delegates;
use serde::{Deserialize, Serialize};

use crate::{CardView, ManaPoolView, PlayerSnapshot};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerView {
    pub seat: u32,
    pub life: i32,
    pub mana_pool: ManaPoolView,
    pub hand: Vec<CardView>,
    pub library: Vec<CardView>,
    pub graveyard: Vec<CardView>,
    pub exile: Vec<CardView>,
    pub command_zone: Vec<CardView>,
    pub battlefield: Vec<CardView>,
}

#[atomic_delegates]
impl PlayerView {
    #[must_use]
    pub fn from_snapshot(seat: u32, player: &PlayerSnapshot) -> Self {}
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;

    use super::PlayerView;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let board = host.snapshot(0);
        let view = PlayerView::from_snapshot(1, &board.players[1]);
        assert_eq!(view.seat, 1);
        assert_eq!(view.life, 20);
        assert_eq!(view.hand.len(), 7);
        assert!(view.hand.iter().all(|card| card.name.is_none()));
    }
}
