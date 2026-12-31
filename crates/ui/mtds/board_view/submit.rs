use verdigris_rule_engine::actions;
use verdigris_rule_engine::testing;

use crate::{BoardView, View};

#[must_use]
pub fn submit(
    view: &mut BoardView,
    player: testing::TestPlayer,
    action: actions::Action,
) -> Option<actions::Rejected> {
    let rejected = view.engine.submit(player, action);
    let board = view.engine.snapshot(0);
    let next = View::from_snapshot(&board, 0, 0, Vec::new());
    view.advance_motion(&next);
    view.view = next;
    rejected
}

// no test_usage necessary
