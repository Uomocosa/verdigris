use std::rc::Rc;

use crate::views;
use gpui::{ClickEvent, Context};

use crate::BoardView;
use views::ClickHandler;

pub fn button_handlers(
    cx: &Context<BoardView>,
) -> (
    ClickHandler,
    ClickHandler,
    ClickHandler,
    ClickHandler,
    ClickHandler,
) {
    let on_pass: ClickHandler =
        Rc::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
            view.pass_priority(cx);
        }));
    let on_next: ClickHandler =
        Rc::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
            view.next_step(cx);
        }));
    let on_attack: ClickHandler =
        Rc::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
            view.attack_all(cx);
        }));
    let on_confirm: ClickHandler =
        Rc::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
            view.confirm_primary(cx);
        }));
    let on_new: ClickHandler =
        Rc::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
            view.new_game(cx);
        }));
    (on_pass, on_next, on_attack, on_confirm, on_new)
}

// no test_usage necessary
