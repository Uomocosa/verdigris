use crate::BoardView;
use crate::testing;

#[must_use]
pub fn board_view_for_preview(state: testing::PreviewBoardState) -> BoardView {
    BoardView::from(testing::engine_for_preview(state))
}

#[cfg(test)]
mod tests {
    use crate::testing::PreviewBoardState;
    use crate::testing::board_view_for_preview;

    #[test]
    fn test_usage() {
        let view = board_view_for_preview(PreviewBoardState::Opening);
        assert_eq!(view.snapshot.turn_number, 1);
        assert_eq!(view.snapshot.players.len(), 2);
    }
}
