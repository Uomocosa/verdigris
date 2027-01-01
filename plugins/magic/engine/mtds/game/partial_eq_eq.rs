use crate::game::Game;

pub fn partial_eq_eq(game: &Game, other: &Game) -> bool {
    let same_players = game.players == other.players;
    let same_active = game.active_player == other.active_player;
    let same_priority = game.priority_holder == other.priority_holder;
    let same_step = game.step == other.step;
    let same_permanents = game.permanents == other.permanents;
    let same_answers = game.answers == other.answers;
    let same_rule = game.rule_id == other.rule_id;
    same_players
        && same_active
        && same_priority
        && same_step
        && same_permanents
        && same_answers
        && same_rule
}

#[cfg(test)]
mod tests {
    use crate::basic::structs::PlayerSnapshot;
    use crate::game::Game;

    use super::partial_eq_eq;

    #[test]
    fn test_usage() {
        let game = Game {
            players: vec![PlayerSnapshot {
                handle: 1,
                life: 20,
                counters: Vec::new(),
            }],
            ..Game::default()
        };
        assert!(partial_eq_eq(&game, &game.clone()));
        assert!(!partial_eq_eq(&game, &Game::default()));
    }
}
