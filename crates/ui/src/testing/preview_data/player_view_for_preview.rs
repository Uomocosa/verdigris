use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MockGame, P1, P2};

use crate::EngineHost;
use crate::testing;
use crate::{PlayerView, View};

#[must_use]
pub fn player_view_for_preview(state: testing::PlayerAreaPreviewState) -> PlayerView {
    match state {
        testing::PlayerAreaPreviewState::OpeningSeat => {
            let mut host = EngineHost::new_two_player();
            View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new())
                .players
                .into_iter()
                .next()
                .expect("two players")
        }
        testing::PlayerAreaPreviewState::DamagedSeatWithTappedCreature => {
            let (game, players) =
                MockGame::new([P1.life(6).battlefield_tapped([GRIZZLY_BEARS]), P2]);
            let mut host = EngineHost { game, players };
            View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new())
                .players
                .into_iter()
                .next()
                .expect("two players")
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::CardView;
    use crate::testing::PlayerAreaPreviewState;
    use crate::testing::player_view_for_preview;

    #[test]
    fn test_usage() {
        let opening = player_view_for_preview(PlayerAreaPreviewState::OpeningSeat);
        assert_eq!(opening.life, 20);
        assert_eq!(opening.hand.len(), 7);
        let damaged =
            player_view_for_preview(PlayerAreaPreviewState::DamagedSeatWithTappedCreature);
        assert_eq!(damaged.life, 6);
        assert!(damaged.battlefield.iter().all(CardView::is_tapped));
    }
}
