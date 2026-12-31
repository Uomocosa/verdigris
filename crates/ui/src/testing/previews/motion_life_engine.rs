use verdigris_rule_engine::mana;
use verdigris_rule_engine::testing::{FOREST, LIGHTNING_BOLT, MockGame, P1, P2};

use crate::EngineHost;

pub fn motion_life_engine() -> EngineHost {
    let (game, players) = MockGame::new([
        P1.battlefield([FOREST, FOREST]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        P2,
    ]);
    EngineHost { game, players }
}

#[cfg(test)]
mod tests {
    use super::motion_life_engine;

    #[test]
    fn test_usage() {
        let mut host = motion_life_engine();
        let board = host.snapshot(0);
        assert!(board.players[0].hand.iter().any(|card| card.name() == "Lightning Bolt"));
        assert_eq!(board.players[1].life, 20);
    }
}
