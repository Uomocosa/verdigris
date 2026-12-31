use crate::Session;
use crate::{BoardMotion, BoardView};
use verdigris_server::{EngineHost, GameFormat, MagicMatch};

pub fn new_game_from_source(view: &mut BoardView) {
    if view.is_online() {
        Session::with_global(Session::queue_new_game);
        return;
    }
    let seed = BoardView::clock_seed();
    view.game = MagicMatch::new(
        GameFormat::OneVsOne,
        &MagicMatch::ready_deck_names(GameFormat::OneVsOne),
        seed,
    )
    .unwrap_or_else(|_| MagicMatch::from_engine_host(EngineHost::new_two_player(), 0));
    view.drive_seat_one = true;
    view.clear_motion();
    view.selected_moves.clear();
    view.damage_amounts.clear();
    view.card_menu = None;
    view.pending_blocker = None;
    view.toast = None;
    view.refresh_from_source();
    view.last_places = BoardMotion::placements(&view.view, &view.last_layout);
}

// no test_usage necessary
