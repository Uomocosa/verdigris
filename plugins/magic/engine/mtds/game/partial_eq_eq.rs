use crate::game::Game;

pub fn partial_eq_eq(game: &Game, other: &Game) -> bool {
    let same_step = game.step == other.step;
    let same_answers = game.answers == other.answers;
    let same_rule = game.rule_id == other.rule_id;
    same_step && same_answers && same_rule
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::terms::ChoiceId;

    use crate::game::Game;

    use super::partial_eq_eq;

    #[test]
    fn test_usage() {
        let game = Game {
            rule_id: ChoiceId("704.5j"),
            ..Game::default()
        };
        assert!(partial_eq_eq(&game, &game.clone()));
        assert!(!partial_eq_eq(&game, &Game::default()));
    }
}
