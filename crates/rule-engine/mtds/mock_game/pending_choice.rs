use crate::actions;
use crate::testing;

pub fn pending_choice(game: &testing::MockGame) -> Option<actions::Choice> {
    game.app
        .world()
        .get_resource::<actions::PendingChoice>()
        .and_then(|pending| (**pending).clone())
}

#[cfg(test)]
mod tests {
    use crate::testing::*;

    use super::pending_choice;

    #[test]
    fn test_usage() {
        let (game, _) = MockGame::new([P1, P2]);
        assert_eq!(pending_choice(&game), None);
    }
}
