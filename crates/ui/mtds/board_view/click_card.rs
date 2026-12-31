use gpui::Context;

use crate::BoardView;
use crate::views;

pub fn click_card(
    view: &mut BoardView,
    target: &views::CardClickTarget,
    cx: &mut Context<BoardView>,
) {
    if view.was_long_press(target.card.id) {
        return;
    }
    let layout = view.last_layout.clone();
    let armed = view.concede_armed();
    let clickables = BoardView::clickables(
        &view.view,
        &layout,
        view.card_menu,
        &view.selected_moves,
        armed,
        &view.damage_amounts,
    );
    if let Some(clickable) = clickables
        .iter()
        .find(|item| {
            item.card == Some(target.card.id) && item.move_number.is_some()
                || item.card == Some(target.card.id)
                    && matches!(
                        item.place,
                        views::ClickPlace::Hand
                            | views::ClickPlace::Battlefield
                            | views::ClickPlace::CommandZone
                    )
        })
        .cloned()
    {
        match view.activate_clickable(&clickable, &layout) {
            Ok(()) => view.toast = None,
            Err(text) => view.toast = Some(text),
        }
    } else if view.card_menu.is_some() {
        view.card_menu = None;
    }
    cx.notify();
}

// no test_usage necessary
