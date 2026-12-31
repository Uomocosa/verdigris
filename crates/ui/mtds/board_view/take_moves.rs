use crate::BoardView;
use crate::Session;

pub fn take_moves(view: &mut BoardView, moves: &[u32], amounts: &[u32]) -> Result<(), String> {
    if view.is_online() {
        let revision = view.view.revision;
        Session::with_global(|session| {
            session.queue_take(revision, moves, amounts);
        });
        return Ok(());
    }
    match view.game.take(0, view.view.revision, moves, amounts) {
        Ok(()) => {
            view.pending_blocker = None;
            view.card_menu = None;
            view.refresh_from_source();
            Ok(())
        }
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use crate::{BoardView, EngineHost, MagicMatch, MoveKind};

    use super::take_moves;

    #[test]
    fn test_usage() {
        let mut board = BoardView::from(MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let revision = board.view.revision;
        let pass = board
            .view
            .moves
            .iter()
            .find(|candidate| candidate.kind == MoveKind::Pass)
            .expect("a pass move")
            .number;
        take_moves(&mut board, &[pass], &[]).expect("passing is accepted");
        assert!(
            board.view.revision > revision,
            "taking a move raises the revision"
        );
    }
}
