use crate::BoardView;
use crate::views;

pub fn press_card(view: &mut BoardView, target: &views::PressTarget) {
    if target.down {
        view.pressed_card = Some(target.card);
        view.press_started_us = Some(view.now_us());
        view.hovered = Some(target.card);
    } else {
        if let (Some(card), Some(started)) = (view.pressed_card, view.press_started_us)
            && card == target.card
        {
            view.last_press = Some((card, started));
        }
        view.pressed_card = None;
        view.press_started_us = None;
        if view.hovered == Some(target.card) {
            view.hovered = None;
        }
    }
}

// no test_usage necessary
