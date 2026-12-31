use verdigris_rule_engine::testing;
use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS, P1, P2};

use crate::{BEARS_IN_HAND, BEARS_IN_LIBRARY, EngineHost, FORESTS_IN_HAND, FORESTS_IN_LIBRARY};

pub fn new_two_player() -> EngineHost {
    let library =
        || [FOREST; FORESTS_IN_LIBRARY].into_iter().chain([GRIZZLY_BEARS; BEARS_IN_LIBRARY]);
    let hand = || [FOREST; FORESTS_IN_HAND].into_iter().chain([GRIZZLY_BEARS; BEARS_IN_HAND]);
    let (mut game, players) = testing::MockGame::new([
        P1.library(library()).hand(hand()),
        P2.library(library()).hand(hand()),
    ]);
    game.tick();
    EngineHost { game, players }
}

#[cfg(test)]
mod tests {
    use super::new_two_player;

    #[test]
    fn test_usage() {
        let host = new_two_player();
        assert_eq!(host.players.len(), 2);
    }
}
