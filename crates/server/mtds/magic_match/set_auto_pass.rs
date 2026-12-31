use crate::MagicMatch;

pub fn set_auto_pass(game: &mut MagicMatch, seat: u32, enabled: bool) {
    if seat > 1 {
        return;
    }
    if let Some(flag) = game.auto_pass.get_mut(usize::try_from(seat).unwrap_or(0)) {
        *flag = enabled;
    }
    if enabled {
        game.settle(Some(seat));
    }
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch};

    use super::set_auto_pass;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        set_auto_pass(&mut game, 0, false);
        assert!(!game.auto_pass[0]);
        set_auto_pass(&mut game, 0, true);
        assert!(game.auto_pass[0]);
        set_auto_pass(&mut game, 9, true);
    }
}
