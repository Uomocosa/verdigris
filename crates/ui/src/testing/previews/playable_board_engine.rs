use bevy::prelude::Entity;
use verdigris_rule_engine::mana;
use verdigris_rule_engine::testing::{
    FOREST, GIANT_GROWTH, GIANT_SPIDER, GRIZZLY_BEARS, MURDER, MockGame, P1, P2, SERRA_ASCENDANT,
    SWAMP, TYPHOID_RATS, WHITE_KNIGHT,
};
use verdigris_rule_engine::turns;

use crate::EngineHost;

pub fn playable_board_engine() -> EngineHost {
    let (game, players) = MockGame::new([
        P1.battlefield([
            FOREST,
            FOREST,
            FOREST,
            GRIZZLY_BEARS,
            GIANT_SPIDER,
            SERRA_ASCENDANT,
        ])
        .hand([FOREST, GIANT_GROWTH, MURDER, GRIZZLY_BEARS])
        .mana_pool(mana![G, G]),
        P2.battlefield([SWAMP, SWAMP, WHITE_KNIGHT, TYPHOID_RATS]).hand([SWAMP, SWAMP, SWAMP]),
    ]);
    let mut host = EngineHost { game, players };
    host.game.tick();
    let [player, _] = host.players;
    for _ in 0..100 {
        let board = host.snapshot(0);
        if board.turn_number >= 3
            && board.active_player == Entity::from(player)
            && board.step == turns::Step::DeclareAttackers
        {
            break;
        }
        host.pass_all();
    }
    host
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::turns;

    use super::playable_board_engine;

    #[test]
    fn test_usage() {
        let mut host = playable_board_engine();
        let board = host.snapshot(0);
        assert_eq!(board.step, turns::Step::DeclareAttackers);
        assert_eq!(board.priority_player, Some(board.players[0].id));
    }
}
