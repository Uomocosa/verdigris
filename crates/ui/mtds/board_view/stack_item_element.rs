use std::rc::Rc;

use gpui::{
    AnyElement, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, rgb,
    rgba,
};

use crate::views;
use crate::{BoardLayout, BoardView, View};

pub fn stack_item_element(
    board: &View,
    layout: &BoardLayout,
    item: &verdigris_server::StackItemView,
    index: usize,
    on_stack_click: &views::StackResolver,
) -> AnyElement {
    let scale = layout.scale;
    let rect = BoardView::stack_item_rect(layout, index);
    let name = item.name.clone().unwrap_or_else(|| "Spell".to_owned());
    let who = if item.controller_seat == 0 {
        "You"
    } else {
        "Opponent"
    };
    let targets = BoardView::target_names(board, item);
    let sub = if targets.is_empty() {
        who.to_owned()
    } else {
        format!("{who} \u{00b7} {}", targets.join(", "))
    };
    let is_top = index == 0;
    let border = if is_top {
        views::SELECTED_GLOW
    } else {
        views::GOLD_RIM
    };
    let stack_id = item.id;
    let resolver = Rc::clone(on_stack_click);
    let handler: views::ClickHandler = Rc::new(
        move |_event: &ClickEvent, window: &mut Window, app: &mut gpui::App| {
            resolver(&stack_id, window, app);
        },
    );
    let (art_from, art_to) = BoardView::art_colours(&name);
    div()
        .id(("stack-item", stack_id))
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.width))
        .h(px(rect.height))
        .rounded(px(9.0 * scale))
        .bg(rgba(views::PANEL_BACKGROUND))
        .border(px(if is_top { 2.0 } else { 1.5 } * scale))
        .border_color(rgba(border))
        .shadow(vec![
            gpui::BoxShadow::new(
                px(0.0),
                px(4.0 * scale),
                gpui::rgba(views::CARD_SHADOW).into(),
            )
            .blur_radius(px(10.0 * scale)),
        ])
        .flex()
        .flex_row()
        .items_center()
        .gap(px(9.0 * scale))
        .p(px(7.0 * scale))
        .on_click(
            move |event: &ClickEvent, window: &mut Window, app: &mut gpui::App| {
                handler(event, window, app);
            },
        )
        .child(
            div()
                .w(px(44.0 * scale))
                .h(px(33.0 * scale))
                .rounded(px(4.0 * scale))
                .bg(linear_gradient(
                    135.0,
                    linear_color_stop(rgb(art_from), 0.0),
                    linear_color_stop(rgb(art_to), 1.0),
                ))
                .flex()
                .items_center()
                .justify_center()
                .font_family("Alegreya")
                .font_weight(FontWeight::EXTRA_BOLD)
                .text_size(px(15.0 * scale))
                .text_color(rgb(0x00ff_ffff))
                .child(name.chars().next().map_or_else(String::new, |first| first.to_string())),
        )
        .child(
            div()
                .flex_col()
                .font_family("Alegreya")
                .font_weight(FontWeight::EXTRA_BOLD)
                .text_size(px(15.0 * scale))
                .text_color(rgb(views::CREAM_TEXT))
                .child(name.clone())
                .child(
                    div()
                        .font_family("Inter")
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(11.0 * scale))
                        .text_color(rgba(views::TEXT_SUBDUED))
                        .child(sub),
                ),
        )
        .into_any_element()
}

// no test_usage necessary
