use crate::game::Game;
use crate::traits;

pub fn borrowed<'reads>(
    game: &Game,
    reads: &'reads dyn traits::engine_reads::EngineReads,
) -> Game<'reads> {
    Game {
        players: game.players.clone(),
        active_player: game.active_player,
        priority_holder: game.priority_holder,
        step: game.step,
        permanents: game.permanents.clone(),
        answers: game.answers.clone(),
        rule_id: game.rule_id,
        reads: Some(reads),
    }
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic::Filter;

    use verdigris_plugin::ReadError;

    use crate::basic::structs::{ObjectSnapshot, PlayerSnapshot};
    use crate::game::Game;
    use crate::traits::engine_reads::EngineReads;

    use super::borrowed;

    #[test]
    fn test_usage() {
        struct StubReads;

        impl EngineReads for StubReads {
            fn read_players(&self) -> Result<Vec<PlayerSnapshot>, ReadError> {
                Ok(vec![PlayerSnapshot {
                    handle: 7,
                    life: 3,
                    counters: Vec::new(),
                }])
            }

            fn read_all(&self, _filter: &Filter) -> Result<Vec<ObjectSnapshot>, ReadError> {
                Ok(Vec::new())
            }

            fn read_active_player(&self) -> Result<Option<u32>, ReadError> {
                Ok(Some(7))
            }
        }

        let reads = StubReads;
        let game = borrowed(&Game::default(), &reads);
        assert_eq!(
            game.read_players().map(|players| players.len()),
            Ok(1),
            "the borrowed game answers through its reads"
        );
        assert_eq!(game.read_active_player(), Ok(Some(7)));
    }
}
