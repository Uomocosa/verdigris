use std::rc::Rc;

use gpui::{
    ClickEvent, Context, InteractiveElement, IntoElement, StatefulInteractiveElement, Styled,
    Window, div,
};

use crate::views;
use crate::{BoardLayout, BoardView};

pub fn portrait_click_targets(
    view: &BoardView,
    layout: &BoardLayout,
    cx: &Context<BoardView>,
) -> Vec<gpui::AnyElement> {
    let mut targets: Vec<gpui::AnyElement> = Vec::new();
    for player in &view.view.players {
        let rect = layout.avatar_rect(player.seat == 1);
        let seat = player.seat;
        let handler: views::ClickHandler = Rc::new(cx.listener(
            move |view: &mut BoardView, _: &ClickEvent, _window, cx| {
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
                        item.place == views::ClickPlace::Portrait
                            && item.move_number.is_some()
                            && ((seat == 0 && item.name == "You")
                                || (seat == 1 && item.name == "Opponent"))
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
        targets.push(
            div()
                .id(("portrait-click", seat))
                .absolute()
                .left(gpui::px(rect.x))
                .top(gpui::px(rect.y))
                .w(gpui::px(rect.width))
                .h(gpui::px(rect.height))
                .on_click(
                    move |event: &ClickEvent, window: &mut Window, app: &mut gpui::App| {
                        handler(event, window, app);
                    },
                )
                .into_any_element(),
        );
    }
    targets
}

// no test_usage necessary
