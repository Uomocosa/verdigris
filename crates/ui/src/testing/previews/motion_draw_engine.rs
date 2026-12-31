use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS, MockGame, P1, P2, SWAMP};
use verdigris_rule_engine::turns;

use crate::EngineHost;

pub fn motion_draw_engine() -> EngineHost {
    let (game, players) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
        P1.active()
            .battlefield([FOREST, GRIZZLY_BEARS])
            .hand([FOREST])
            .library([FOREST, FOREST, FOREST]),
        P2.battlefield([SWAMP, GRIZZLY_BEARS]).hand([SWAMP, SWAMP]),
    ]);
    EngineHost { game, players }
}

#[cfg(test)]
mod tests {
    use super::motion_draw_engine;

    #[test]
    fn test_usage() {
        let mut host = motion_draw_engine();
        let board = host.snapshot(0);
        assert_eq!(board.step, verdigris_rule_engine::turns::Step::Upkeep);
        assert_eq!(board.players[0].hand.len(), 1);
    }
}
