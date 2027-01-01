use crate::BoardView;
use crate::Session;

pub fn sync_from_online(view: &mut BoardView) {
    if !view.is_online() {
        return;
    }
    let (next, toast, toast_serial) = Session::with_global(|session| {
        (
            session.board_view(),
            session.toast.clone(),
            session.toast_serial,
        )
    });
    if let Some(next) = next
        && view.online_view_revision != Some(next.revision)
    {
        view.online_view_revision = Some(next.revision);
        view.selected_moves.clear();
        view.pending_blocker = None;
        view.card_menu = None;
        view.toast = None;
        view.concede_until_us = None;
        view.damage_amounts.clear();
        view.advance_motion(&next);
        view.view = next;
        view.init_damage_amounts();
    }
    if toast_serial != view.online_toast_serial {
        view.online_toast_serial = toast_serial;
        if let Some(toast) = toast {
            view.toast = Some(toast);
        }
    }
}

// no test_usage necessary
