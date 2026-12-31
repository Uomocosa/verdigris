use crate::BoardView;

pub fn refresh_from_source(view: &mut BoardView) {
    let next = view.game.view(0);
    if next.revision != view.view.revision {
        view.selected_moves.clear();
        view.pending_blocker = None;
        view.card_menu = None;
        view.concede_until_us = None;
        view.damage_amounts.clear();
    }
    view.advance_motion(&next);
    view.view = next;
    view.init_damage_amounts();
}

// no test_usage necessary
