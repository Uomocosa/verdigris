use std::rc::Rc;

use gpui::Context;

use crate::BoardView;
use crate::views::{CardClickResolver, CardClickTarget, HoverResolver, PressResolver, PressTarget};

pub fn card_handlers(cx: &Context<BoardView>) -> (CardClickResolver, HoverResolver, PressResolver) {
    let resolver: CardClickResolver = Rc::new(cx.listener(
        |view: &mut BoardView, target: &CardClickTarget, _window, cx| {
            view.click_card(target, cx);
        },
    ));
    let hovered: HoverResolver = Rc::new(cx.listener(
        |view: &mut BoardView, entity: &Option<u64>, _window, cx| {
            view.hovered = *entity;
            cx.notify();
        },
    ));
    let pressed: PressResolver = Rc::new(cx.listener(
        |view: &mut BoardView, target: &PressTarget, _window, cx| {
            view.press_card(target);
            cx.notify();
        },
    ));
    (resolver, hovered, pressed)
}

// no test_usage necessary
