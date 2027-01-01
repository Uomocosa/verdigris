use gpui::{AsyncApp, WeakEntity};

use crate::BoardView;
use crate::Session;

pub fn register_board(session: &mut Session, app: AsyncApp, entity: WeakEntity<BoardView>) {
    session.board_app = Some(app);
    session.board_entity = Some(entity);
}

// no test_usage necessary
