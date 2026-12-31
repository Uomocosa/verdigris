use verdigris_rule_engine::actions;
use verdigris_rule_engine::testing;

use crate::BoardView;

#[must_use]
pub fn submit(
    view: &mut BoardView,
    player: testing::TestPlayer,
    action: actions::Action,
) -> Option<actions::Rejected> {
    let rejected = view.engine.submit(player, action);
    let next = view.engine.snapshot(0);
    view.advance_motion(&next);
    view.snapshot = next;
    rejected
}

// no test_usage necessary
