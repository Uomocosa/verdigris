use verdigris_rule_engine::mana;
use verdigris_rule_engine::testing::{
    FOREST, GIANT_SPIDER, GRIZZLY_BEARS, MURDER, MockGame, P1, P2, SWAMP,
};

use crate::EngineHost;

pub fn motion_destroy_engine() -> EngineHost {
    let (game, players) = MockGame::new([
        P1.battlefield([FOREST, FOREST, GRIZZLY_BEARS]).hand([MURDER]).mana_pool(mana![B, B, B]),
        P2.battlefield([SWAMP, GRIZZLY_BEARS, GIANT_SPIDER, GRIZZLY_BEARS]),
    ]);
    EngineHost { game, players }
}

#[cfg(test)]
mod tests {
    use super::motion_destroy_engine;

    #[test]
    fn test_usage() {
        let mut host = motion_destroy_engine();
        let board = host.snapshot(0);
        assert!(board.players[0].hand.iter().any(|card| card.name() == "Murder"));
        assert_eq!(board.players[1].battlefield.len(), 4);
    }
}
