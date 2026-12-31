use crate::View;

pub fn choice_label(board: &View) -> Option<String> {
    let question = board.question.as_ref()?;
    let label = "Player 1";
    if question.text.ends_with("/discard") {
        let count = question.maximum;
        let noun = if count == 1 { "card" } else { "cards" };
        return Some(format!("{label}: discard {count} {noun}"));
    }
    Some(format!("{label}: {}", question.text))
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MockGame, P1, P2};

    use crate::{BoardView, EngineHost, View};

    use super::choice_label;

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        assert_eq!(choice_label(&view.view), None);

        let (mut game, players) = MockGame::new([P1.hand([GRIZZLY_BEARS; 8]), P2]);
        let [first, second] = players;
        game.play([first.end_turn(), second.end_turn()]).expect("turn ends");
        let mut host = EngineHost { game, players };
        let board = host.snapshot(0);
        assert_eq!(
            choice_label(&View::from_snapshot(&board, 0, 0, Vec::new())),
            Some("Player 1: discard 1 card".to_owned())
        );
        let board = host.snapshot(0);
        assert_eq!(
            choice_label(&View::from_snapshot(&board, 1, 0, Vec::new())),
            None
        );
    }
}
