use crate::game::Game;
use crate::traits;

pub fn borrowed<'reads>(
    game: &Game,
    reads: &'reads dyn traits::engine_reads::EngineReads,
) -> Game<'reads> {
    Game {
        step: game.step,
        answers: game.answers.clone(),
        rule_id: game.rule_id,
        reads: Some(reads),
    }
}

#[cfg(test)]
mod tests {
    use crate::{FixedReads, Game};

    use super::borrowed;

    #[test]
    fn test_usage() {
        let reads = FixedReads {
            active_player: Some(7),
            ..FixedReads::default()
        };
        let game = borrowed(&Game::default(), &reads);
        assert_eq!(game.read_active_player(), Ok(Some(7)));
    }
}
