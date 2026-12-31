use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MockGame, P1, P2};

use crate::EngineHost;
use crate::PlayerSnapshot;
use crate::testing;

#[must_use]
pub fn player_snapshot_for_preview(state: testing::PlayerAreaPreviewState) -> PlayerSnapshot {
    match state {
        testing::PlayerAreaPreviewState::OpeningSeat => {
            let mut host = EngineHost::new_two_player();
            host.snapshot(0).players.first().expect("two players").clone()
        }
        testing::PlayerAreaPreviewState::DamagedSeatWithTappedCreature => {
            let (game, players) =
                MockGame::new([P1.life(6).battlefield_tapped([GRIZZLY_BEARS]), P2]);
            let mut host = EngineHost { game, players };
            host.snapshot(0).players.first().expect("two players").clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::CardSnapshot;
    use crate::testing::PlayerAreaPreviewState;
    use crate::testing::player_snapshot_for_preview;

    #[test]
    fn test_usage() {
        let opening = player_snapshot_for_preview(PlayerAreaPreviewState::OpeningSeat);
        assert_eq!(opening.life, 20);
        assert_eq!(opening.hand.len(), 7);
        let damaged =
            player_snapshot_for_preview(PlayerAreaPreviewState::DamagedSeatWithTappedCreature);
        assert_eq!(damaged.life, 6);
        assert!(damaged.battlefield.iter().all(CardSnapshot::is_tapped));
    }
}
