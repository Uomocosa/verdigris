use crate::BoardView;
use crate::testing;

#[must_use]
pub fn board_view_for_preview(state: testing::PreviewBoardState) -> BoardView {
    BoardView::from(verdigris_server::MagicMatch::from_engine_host(
        testing::engine_for_preview(state),
        0,
    ))
}

#[cfg(test)]
mod tests {
    use crate::testing::PreviewBoardState;
    use crate::testing::board_view_for_preview;

    #[test]
    fn test_usage() {
        let view = board_view_for_preview(PreviewBoardState::Opening);
        assert_eq!(view.view.turn_number, 1);
        assert_eq!(view.view.players.len(), 2);
    }
}
