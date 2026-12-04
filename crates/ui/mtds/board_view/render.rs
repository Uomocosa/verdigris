use std::rc::Rc;

use bevy::prelude::Entity;
use gpui::{ClickEvent, Context, IntoElement, ParentElement, Styled, Window, div, px, rgb};

use crate::BoardLayout;
use crate::BoardView;
use crate::constants::{BACKGROUND, HEADER_BACKGROUND, TEXT};
use crate::layout;
use crate::views::{self, CardClickResolver, CardClickTarget, ClickHandler, HoverResolver};

pub fn render(view: &BoardView, window: &Window, cx: &Context<BoardView>) -> impl IntoElement {
    let board = &view.snapshot;
    let resolver: CardClickResolver = Rc::new(cx.listener(
        |view: &mut BoardView, target: &CardClickTarget, _window, cx| {
            view.click_card(target, cx);
        },
    ));
    let hovered: HoverResolver = Rc::new(cx.listener(
        |view: &mut BoardView, entity: &Option<Entity>, _window, cx| {
            view.hovered = *entity;
            cx.notify();
        },
    ));
    let on_pass: ClickHandler =
        Box::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
            view.pass_priority(cx);
        }));
    let on_next: ClickHandler =
        Box::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
            view.next_step(cx);
        }));
    let on_attack: ClickHandler =
        Box::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
            view.attack_all(cx);
        }));
    let on_new: ClickHandler =
        Box::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
            view.new_game(cx);
        }));
    let viewport = window.viewport_size();
    let layout = BoardLayout::from_viewport(f32::from(viewport.width), f32::from(viewport.height));
    let available_width = (f32::from(viewport.width) - 64.0).max(1.0);
    let (opponent, active) = BoardView::scaled_areas(
        board,
        &layout,
        available_width,
        f32::from(viewport.height),
        &resolver,
        &hovered,
    );

    let game_over = board.is_game_over;
    let can_attack = !game_over && BoardView::attack_action(board).is_some();
    let action_bar = views::ActionBar {
        can_attack,
        on_pass: if game_over { None } else { Some(on_pass) },
        on_next: if game_over { None } else { Some(on_next) },
        on_attack: if can_attack { Some(on_attack) } else { None },
        on_new_game: Some(on_new),
    };

    let mut root = div()
        .flex()
        .flex_col()
        .size_full()
        .gap(px(6.0))
        .p(px(12.0))
        .relative()
        .bg(rgb(BACKGROUND))
        .text_color(rgb(TEXT))
        .font_family("Inter");
    let divider = div().h(px(1.0)).w_full().bg(rgb(HEADER_BACKGROUND));
    root = root.child(opponent);
    if layout.orientation == layout::Orientation::Portrait {
        root = root.child(BoardView::phase_bar(board, view.toast.clone(), action_bar));
        root = root.child(active);
    } else {
        root = root.child(divider);
        root = root.child(active);
        root = root.child(BoardView::phase_bar(board, view.toast.clone(), action_bar));
    }
    if let Some(inspected) = view.hovered_card() {
        root = root.child(BoardView::inspect_overlay(
            &inspected,
            layout.orientation,
            &hovered,
        ));
    }
    if let Some(overlay) = BoardView::win_overlay(board) {
        root = root.child(overlay);
    }
    root
}

// no test_usage necessary
