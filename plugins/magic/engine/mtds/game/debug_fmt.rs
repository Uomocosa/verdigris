use crate::game::Game;

pub fn debug_fmt(game: &Game, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let mut debug = formatter.debug_struct("Game");
    debug.field("players", &game.players);
    debug.field("active_player", &game.active_player);
    debug.field("priority_holder", &game.priority_holder);
    debug.field("step", &game.step);
    debug.field("permanents", &game.permanents);
    debug.field("answers", &game.answers);
    debug.field("rule_id", &game.rule_id);
    debug.finish()
}

#[cfg(test)]
mod tests {
    use crate::game::Game;

    use super::debug_fmt;

    #[test]
    fn test_usage() {
        let game = Game::default();
        let writer = std::fmt::from_fn(|formatter| debug_fmt(&game, formatter));
        let shown = writer.to_string();
        assert!(shown.contains("rule_id"), "{shown}");
    }
}
