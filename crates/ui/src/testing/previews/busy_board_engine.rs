use verdigris_rule_engine::mana;
use verdigris_rule_engine::testing::{
    AWAKENING_OF_VITU_GHAZI, FOREST, GIANT_GROWTH, GRIZZLY_BEARS, MockGame, P1, P2,
};

use crate::EngineHost;

pub fn busy_board_engine() -> EngineHost {
    let (mut game, players) = MockGame::new([
        P1.battlefield([
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            FOREST,
            FOREST,
            FOREST,
            FOREST,
        ])
        .battlefield_tapped([GRIZZLY_BEARS, FOREST])
        .hand([
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            FOREST,
            FOREST,
            GIANT_GROWTH,
            AWAKENING_OF_VITU_GHAZI,
            FOREST,
            GRIZZLY_BEARS,
            FOREST,
        ])
        .mana_pool(mana![G, G, G, G, G, G]),
        P2.battlefield([
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            FOREST,
            FOREST,
            FOREST,
            FOREST,
        ])
        .battlefield_tapped([GRIZZLY_BEARS, FOREST])
        .hand([FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST]),
    ]);
    let [p1, p2] = players;
    let bears = game
        .player(p1)
        .cards_in(verdigris_rule_engine::BATTLEFIELD)
        .exactly::<5>(GRIZZLY_BEARS)
        .expect("five bears");
    let forests = game
        .player(p1)
        .cards_in(verdigris_rule_engine::BATTLEFIELD)
        .exactly::<5>(FOREST)
        .expect("five forests");
    let growth = game
        .player(p1)
        .cards_in(verdigris_rule_engine::HAND)
        .exactly::<1>(GIANT_GROWTH)
        .expect("giant growth");
    let awakening = game
        .player(p1)
        .cards_in(verdigris_rule_engine::HAND)
        .exactly::<1>(AWAKENING_OF_VITU_GHAZI)
        .expect("awakening");
    let _ = game.play([
        p1.cast(growth[0]).targeting(bears[0]),
        p1.pass_priority(),
        p2.pass_priority(),
        p1.cast(awakening[0]).targeting(forests[0]),
        p1.pass_priority(),
        p2.pass_priority(),
    ]);
    EngineHost { game, players }
}

#[cfg(test)]
mod tests {
    use super::busy_board_engine;

    #[test]
    fn test_usage() {
        let mut host = busy_board_engine();
        let board = host.snapshot();
        assert_eq!(board.players.len(), 2);
        assert_eq!(board.players[0].battlefield.len(), 10);
    }
}
