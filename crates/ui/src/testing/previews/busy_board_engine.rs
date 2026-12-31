use verdigris_rule_engine::mana;
use verdigris_rule_engine::testing::{
    BONESPLITTER, COLOSSAL_DREADMAW, FOREST, GIANT_GROWTH, GIANT_SPIDER, GRIZZLY_BEARS,
    ISAMARU_HOUND_OF_KONDA, MOUNTAIN, MURDER, MockGame, P1, P2, SERRA_ASCENDANT, SWAMP,
    THE_MIND_STONE, TYPHOID_RATS, WATCHWOLF, WHITE_KNIGHT, WIND_DRAKE,
};

use crate::EngineHost;

pub fn busy_board_engine() -> EngineHost {
    let (mut game, players) = MockGame::new([
        P1.battlefield([
            FOREST,
            FOREST,
            FOREST,
            FOREST,
            THE_MIND_STONE,
            BONESPLITTER,
            SERRA_ASCENDANT,
            GRIZZLY_BEARS,
            GIANT_SPIDER,
        ])
        .battlefield_tapped([MOUNTAIN, COLOSSAL_DREADMAW])
        .hand([
            FOREST,
            GIANT_GROWTH,
            GRIZZLY_BEARS,
            WATCHWOLF,
            MURDER,
            WIND_DRAKE,
            COLOSSAL_DREADMAW,
            GIANT_GROWTH,
        ])
        .mana_pool(mana![G, G, G, G, G, G]),
        P2.battlefield([
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
            WHITE_KNIGHT,
            WIND_DRAKE,
            TYPHOID_RATS,
        ])
        .battlefield_tapped([SWAMP, ISAMARU_HOUND_OF_KONDA])
        .hand([SWAMP, SWAMP, SWAMP, SWAMP, SWAMP]),
    ]);
    let [p1, p2] = players;
    let bears = game
        .player(p1)
        .cards_in(verdigris_rule_engine::BATTLEFIELD)
        .exactly::<1>(GRIZZLY_BEARS)
        .expect("one bears");
    let growths = game
        .player(p1)
        .cards_in(verdigris_rule_engine::HAND)
        .exactly::<2>(GIANT_GROWTH)
        .expect("two giant growths");
    let _ = game.play([
        p1.cast(growths[0]).targeting(bears[0]),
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
        let board = host.snapshot(0);
        assert_eq!(board.players.len(), 2);
        let mine = board.players.first().expect("two players");
        assert_eq!(mine.battlefield.len(), 11);
        assert_eq!(mine.hand.len(), 7);
        let bears =
            mine.battlefield.iter().find(|card| card.name() == "Grizzly Bears").expect("bears");
        assert!(
            crate::CardView::from(bears).is_buffed(),
            "raised by Giant Growth"
        );
        let opponent = board.players.get(1).expect("opponent");
        assert_eq!(opponent.battlefield.len(), 10);
        assert_eq!(opponent.hand.len(), 5);
    }
}
