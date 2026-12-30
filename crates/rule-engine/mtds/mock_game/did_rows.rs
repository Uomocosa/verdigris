use crate::history;
use crate::testing;
use magic_vocabulary::logic::event::Event;

pub fn did_rows<E: Event>(game: &testing::MockGame) -> Vec<history::HappenedRow> {
    game.app
        .world()
        .iter_entities()
        .find_map(|entity| entity.get::<history::GameHistory>())
        .map_or_else(Vec::new, |history| {
            history.happened_rows.iter().copied().filter(|row| row.event == *E::ID).collect()
        })
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::testing::*;

    use super::did_rows;

    #[test]
    fn test_usage() {
        let (game, _) = MockGame::new([P1, P2]);
        assert_eq!(did_rows::<events::Draw>(&game), Vec::new());
    }
}
