use verdigris_rule_engine::cards::LandType;
use verdigris_rule_engine::testing;

use crate::CardSnapshot;
use crate::EngineHost;

pub fn available_mana(
    host: &EngineHost,
    seat_player: testing::TestPlayer,
    battlefield: &[CardSnapshot],
) -> [u32; 6] {
    let pool = host.game.mana_pool(seat_player);
    let mut counts = [
        pool.white,
        pool.blue,
        pool.black,
        pool.red,
        pool.green,
        pool.colorless,
    ];
    for source in battlefield {
        if source.is_tapped() || !source.has_mana_ability() {
            continue;
        }
        let land_color = source.current_characteristics.as_ref().and_then(|current| {
            current.subtypes.iter_known().find_map(LandType::from_subtype).map(LandType::color)
        });
        let index =
            source.colors().first().copied().or(land_color).map_or(5, EngineHost::mana_index);
        if let Some(count) = counts.get_mut(index) {
            *count = count.saturating_add(1);
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;

    use super::available_mana;

    #[test]
    fn test_usage() {
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{FOREST, MockGame, P1, P2};

        let host = EngineHost::new_two_player();
        let [player, _] = host.players;
        assert_eq!(available_mana(&host, player, &[]), [0; 6]);
        let (game, players) =
            MockGame::new([P1.battlefield([FOREST, FOREST]).mana_pool(mana![G]), P2]);
        let mut host = EngineHost { game, players };
        host.game.tick();
        let board = host.snapshot(0);
        let [first, _] = host.players;
        assert_eq!(
            available_mana(&host, first, &board.players[0].battlefield),
            [0, 0, 0, 0, 3, 0],
            "one green in the pool plus two untapped Forests"
        );
    }
}
