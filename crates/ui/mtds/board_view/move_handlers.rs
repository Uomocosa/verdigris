use std::rc::Rc;

use gpui::{ClickEvent, Context};

use crate::BoardView;
use crate::views;

pub fn move_handlers(
    cx: &Context<BoardView>,
) -> (
    views::ClickHandler,
    views::MoveResolver,
    views::DamageResolver,
    views::StackResolver,
) {
    let on_concede: views::ClickHandler =
        Rc::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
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
            if let Some(concede) = clickables
                .iter()
                .find(|item| item.name == "Concede" || item.name == "Really concede?")
                .cloned()
            {
                match view.activate_clickable(&concede, &layout) {
                    Ok(()) => view.toast = None,
                    Err(text) => view.toast = Some(text),
                }
            }
            cx.notify();
        }));
    let on_move: views::MoveResolver = Rc::new(cx.listener(
        |view: &mut BoardView, number: &u32, _window, cx| {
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
            if let Some(clickable) =
                clickables.iter().find(|item| item.move_number == Some(*number)).cloned()
            {
                let _ = layout;
                match view.activate_clickable(&clickable, &layout) {
                    Ok(()) => view.toast = None,
                    Err(text) => view.toast = Some(text),
                }
            }
            cx.notify();
        },
    ));
    let on_damage: views::DamageResolver = Rc::new(cx.listener(
        |view: &mut BoardView, adjust: &(u32, i32), _window, cx| {
            let (number, delta) = *adjust;
            view.damage_adjust(number, delta);
            cx.notify();
        },
    ));
    let on_stack: views::StackResolver = Rc::new(cx.listener(
        |view: &mut BoardView, stack_id: &u64, _window, cx| {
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
                    item.place == views::ClickPlace::Stack
                        && item.move_number.is_some()
                        && BoardView::board_stack_matches(&view.view, item, *stack_id)
                })
                .cloned()
            {
                match view.activate_clickable(&clickable, &layout) {
                    Ok(()) => view.toast = None,
                    Err(text) => view.toast = Some(text),
                }
            }
            cx.notify();
        },
    ));
    (on_concede, on_move, on_damage, on_stack)
}

// no test_usage necessary
