use std::collections::BTreeMap;

use crate::MagicMatch;

pub fn restart(game: &mut MagicMatch, seed: u64) {
    let format = game.format;
    let deck_names = game.deck_names.clone();
    if let Ok((host, starting_seat)) = MagicMatch::build_host(format, &deck_names, seed) {
        game.host = host;
        game.starting_seat = starting_seat;
        game.revision = game.revision.saturating_add(1);
        game.offered = [Vec::new(), Vec::new()];
        game.hidden_ids = BTreeMap::new();
        game.hidden_rng = seed ^ 0xE703_7ED1_A0B4_28DB;
        game.declared_step = None;
        game.settle();
    }
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch};

    use super::restart;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let revision = game.view(game.starting_seat).revision;
        restart(&mut game, 11);
        let view = game.view(game.starting_seat);
        assert!(view.revision > revision);
        assert_eq!(view.turn_number, 1);
        assert!(!view.is_game_over);
    }
}
