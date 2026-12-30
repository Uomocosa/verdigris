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
        use crate::testing;
        use crate::testing::PreviewBoardState;

        let host = EngineHost::new_two_player();
        let [player, _] = host.players;
        assert_eq!(available_mana(&host, player, &[]), [0; 6]);
        let mut busy = testing::engine_for_preview(PreviewBoardState::BusyBoard);
        let board = busy.snapshot();
        let [first, _] = busy.players;
        assert_eq!(
            available_mana(&busy, first, &board.players[0].battlefield),
            [1, 0, 0, 0, 9, 0],
            "five green in the pool plus four untapped Forests; the Mind Stone counts as white"
        );
    }
}
