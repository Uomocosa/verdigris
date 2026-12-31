use crate::MagicMatch;

pub fn pseudonym_for(game: &mut MagicMatch, real_id: u64) -> u64 {
    if let Some(existing) = game.hidden_ids.get(&real_id) {
        return *existing;
    }
    let mut candidate = MagicMatch::next_random(&mut game.hidden_rng);
    while candidate == 0
        || candidate == real_id
        || game.hidden_ids.values().any(|held| *held == candidate)
    {
        candidate = MagicMatch::next_random(&mut game.hidden_rng);
    }
    game.hidden_ids.insert(real_id, candidate);
    candidate
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch};

    use super::pseudonym_for;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let first = pseudonym_for(&mut game, 41);
        assert_ne!(first, 41);
        assert_eq!(
            pseudonym_for(&mut game, 41),
            first,
            "one hidden card keeps one name"
        );
        assert_ne!(pseudonym_for(&mut game, 42), first);
    }
}
